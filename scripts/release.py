#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
发布入口

LOCAL:
    推导 full 版本 -> 定位构建目录 -> 读产物记录 -> 构造 latest-develop.json ->
    签名 + 计算摘要 -> 构造 versions.json -> 退出

CI:
    校验 tag -> 鉴权 -> 发布说明 / 变更记录 -> 读产物记录 -> 构造 latest-{github|cnb}.json ->
    签名 + 计算摘要 -> 合并版本索引 -> 按源渲染发布页正文 -> GitHub / CNB 双平台串行发布

用法:
    uv run ./scripts/release.py -v 0.1.0 -m local -s normal
    uv run ./scripts/release.py -v 0.1.0 -m ci
"""

import argparse
import sys
from datetime import UTC, datetime
from pathlib import Path

from build import hasher, metadata, signer
from cli import cnb as cnb_cli
from cli import gh, git, tauri
from common.constant.paths import ASSETS_DIR, LOCAL_RELEASE_DIR, VERSIONS_INDEX_SOURCE_PATH
from common.constant.repo import CNB_REPO, GITHUB_REPO
from common.constant.updater import VERSIONS_INDEX_FILENAME
from common.entity.latest_manifest import Manifest
from common.entity.version import Version, VersionError
from common.entity.version_index import ManifestDigest
from common.enums.mode import Mode
from common.enums.severity import Severity
from common.enums.source import Source
from common.logger import error, info, warning
from release import assets as release_assets
from release import cnb as cnb_release
from release import github as github_release
from release import latest_manifest, release_body, section, versions_index
from release import section as release_section
from util.sigint import graceful_sigint
from util.str_format import join_repr


class ReleaseError(Exception):
    pass


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="发布入口")

    _ = parser.add_argument("-v", "--version", required=True, metavar="VERSION", help="语义化版本号")
    _ = parser.add_argument("-m", "--mode", required=True, choices=Mode.values(), help="发布模式")
    _ = parser.add_argument("-s", "--severity", choices=Severity.values(), help="严重级别")
    _ = parser.add_argument("--draft", action="store_true", help="是否草稿模式发布")

    return parser.parse_args()


def sign_and_digest(path: Path) -> ManifestDigest:
    """对清单签名并算摘要"""
    return ManifestDigest(sha256=hasher.digest(path), signature=signer.signature(path))


def changelog_or_none(version: Version, *, draft: bool) -> str | None:
    """开发者变更"""
    try:
        return section.extract_changelog(version)
    except (release_section.SectionNotFound, release_section.SectionAmbiguous, release_section.SectionEmpty) as e:
        if not draft:
            raise
        warning(f"草稿发布未取到变更记录，发布页正文将省略「开发者变更」: {e}")
        return None


def release_local(version: Version, severity: Severity) -> None:
    """LOCAL：清单 / 索引"""
    directory = LOCAL_RELEASE_DIR / str(version)
    if not directory.exists():
        raise ReleaseError(
            f"未找到本地构建目录 {str(directory)!r}，如果构建后切换过分支或产生过新提交，版本会发送变化，请重新构建"
        )
    info(f"本地构建目录: {str(directory)!r}")

    notes = section.local_marker(version)
    discovered = release_assets.load(directory, version, Mode.LOCAL)

    manifest = latest_manifest.build(version, notes, severity, discovered, Source.DEVELOP)
    manifest_path = latest_manifest.write(manifest, directory / Manifest.name(Source.DEVELOP))
    digest = sign_and_digest(manifest_path)
    entries = versions_index.merge([], version, severity, {Source.DEVELOP: digest})
    index_path = versions_index.write(directory / VERSIONS_INDEX_FILENAME, entries)
    info(f"已写入清单 {str(manifest_path)!r} 与版本索引 {str(index_path)!r}")
    info(f"如需联调，请在新终端内执行：just serve {directory.name}")


def release_ci(version: Version, draft: bool) -> None:
    """CI：鉴权 -> 说明 -> 加载产物 -> 双清单 -> 签名 + 摘要 -> 版本索引 -> 双平台发布"""
    try:
        gh.auth()
        cnb_cli.auth()
    except (gh.GhError, cnb_cli.CnbError) as err:
        raise ReleaseError(f"发布鉴权失败: {err}") from err

    # 清单用极简文本，发布页正文另行渲染；草稿两侧都退化为占位
    if draft:
        manifest_notes = section.draft_marker(version)
        body_notes = None
    else:
        manifest_notes = section.extract_release_notes(version)
        body_notes = manifest_notes
    changelog = changelog_or_none(version, draft=draft)

    discovered = release_assets.load(ASSETS_DIR, version, Mode.CI)

    repo_entries = versions_index.read(VERSIONS_INDEX_SOURCE_PATH)
    # 仓库里可能有"已排期但尚未发布"的更高版本，只取不高于当前版本的
    before = [entry for entry in repo_entries if entry.version <= version]
    if len(before) < len(repo_entries):
        ahead = join_repr([str(entry.version) for entry in repo_entries if entry.version > version])
        warning(f"仓库索引含未发布的更高版本 {ahead}，已从本次上传的索引中排除")
    current = versions_index.find(before, version)
    if current is None:
        severity = Severity.default()
        warning(f"仓库版本索引未标定 {version}，按 {severity.value!r} 兜底并写入")
    else:
        severity = current.severity

    # 两个清单与两份正文共用同一个发布时间，避免三处差几毫秒
    publish_date = datetime.now(UTC)

    manifests = {
        source: latest_manifest.write(
            latest_manifest.build(version, manifest_notes, severity, discovered, source, publish_date=publish_date),
            ASSETS_DIR / Manifest.name(source),
        )
        for source in (Source.GITHUB, Source.CNB)
    }
    digests = {source: sign_and_digest(path) for source, path in manifests.items()}

    after = versions_index.merge(before, version, severity, digests)
    versions_index.assert_preserved(before, after, version)
    index_path = versions_index.write(ASSETS_DIR / VERSIONS_INDEX_FILENAME, after)

    sha = git.head_hash()
    tag = version.to_tag()

    bodies = {
        source: release_body.render(
            version,
            discovered,
            source=source,
            severity=severity,
            publish_date=publish_date,
            commit_hash=sha,
            notes=body_notes,
            changelog=changelog,
        )
        for source in (Source.GITHUB, Source.CNB)
    }
    body_paths: dict[Source, Path] = {}
    for source, body in bodies.items():
        path = ASSETS_DIR / f"release-body-{source.value}.md"
        _ = path.write_text(body, encoding="UTF-8", newline="\n")
        body_paths[source] = path
    info(f"已渲染发布页正文 {join_repr(str(path) for path in body_paths.values())}")

    binaries = [asset.path for asset in discovered]

    github_release.ensure_tag(GITHUB_REPO, tag, sha)
    github_release.publish(
        GITHUB_REPO,
        version,
        tag,
        body_paths[Source.GITHUB],
        [*binaries, manifests[Source.GITHUB], index_path],
        draft=draft,
    )

    cnb_release.ensure_tag(CNB_REPO, tag, sha)
    cnb_release.publish(
        CNB_REPO,
        version,
        tag,
        body_paths[Source.CNB],
        [*binaries, manifests[Source.CNB], index_path],
        draft=draft,
    )

    info(f"发布完成: {tag}")


def main() -> int:
    args = parse_args()
    mode = Mode(args.mode)

    if mode == Mode.LOCAL:
        if args.draft:
            warning("--draft 仅用于 CI，LOCAL 忽略")
        version = Version.parse(args.version, erase_build_metadata=False)
        if version.build is None:
            version = Version.parse(f"{version}+{metadata.build_metadata()}")
            info(f"本地发布传递的版本号不完整，已自动追加构建信息: {version}")
        severity = Severity(args.severity) if args.severity is not None else Severity.default()
        release_local(version, severity)
        return 0

    if args.severity is not None:
        warning("-s/--severity 仅用于 LOCAL，CI 的 severity 来自仓库版本索引")

    version = Version.parse(args.version, erase_build_metadata=True)
    release_ci(version, args.draft)
    return 0


if __name__ == "__main__":
    with graceful_sigint() as is_interrupted:
        try:
            sys.exit(main())
        except (
            ReleaseError,
            VersionError,
            git.GitError,
            release_assets.AssetManifestError,
            release_body.ReleaseBodyError,
            release_section.SectionNotFound,
            release_section.SectionAmbiguous,
            release_section.SectionEmpty,
            latest_manifest.ManifestError,
            hasher.Sha256Error,
            signer.SignError,
            tauri.TauriError,
            versions_index.VersionIndexError,
            github_release.GithubReleaseError,
            cnb_release.CnbReleaseError,
            gh.GhError,
            cnb_cli.CnbError,
        ) as e:
            if not is_interrupted():
                error(f"发布失败: {e}")
                sys.exit(1)
