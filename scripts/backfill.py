#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
把线上版本索引同步进仓库

用法：

    uv run ./scripts/backfill.py               # 校验 + 同步
    uv run ./scripts/backfill.py --check       # 只校验，落后则退出 1
    uv run ./scripts/backfill.py -e 0.8.6      # 发布后自检
"""

import argparse
import json
import sys
import time
from collections.abc import Iterator
from typing import Any

from build import metadata
from cli import cnb, gh
from common.constant.paths import VERSIONS_INDEX_SOURCE_PATH
from common.constant.repo import CNB_REPO, GITHUB_REPO, LONG_LIVED_BRANCHES
from common.constant.updater import VERSIONS_INDEX_FILENAME
from common.entity.latest_manifest import Manifest
from common.entity.version import Version, VersionError
from common.entity.version_index import VersionIndex
from common.enums.source import RELEASE_SOURCES, Source
from common.logger import error, info, success, warning
from release import versions_index


class BackfillError(Exception):
    """线上索引与仓库索引不一致，或数据取不到"""


# latest 索引的传播有延迟：`-e` 时等目标版本出现
RETRY_TIMES = 3
RETRY_DELAY = 5


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="把线上版本索引同步进仓库")

    _ = parser.add_argument("-c", "--check", action="store_true", help="只读校验是否落后，是则以 1 退出")
    _ = parser.add_argument("-e", "--expect", metavar="VERSION", help="发布后只读自检索引须已含该版本且该版本两源自洽")

    return parser.parse_args()


def _index(source: Source) -> list[VersionIndex]:
    """latest Release 附带的 versions.json"""
    label = f"[{source.value}] 版本索引"
    if source is Source.GITHUB:
        body = gh.download_asset(GITHUB_REPO, VERSIONS_INDEX_FILENAME)
        return versions_index.parse(body.decode("UTF-8", "replace"), label=label)
    if source is Source.CNB:
        tag = str(cnb.latest_release(CNB_REPO)["tag_name"])
        return versions_index.from_raw(cnb.release_asset_json(CNB_REPO, tag, VERSIONS_INDEX_FILENAME), label=label)
    raise AssertionError(source)


def _indexes(expect: Version | None) -> dict[Source, list[VersionIndex]]:
    """拉两源索引；给了 `expect` 时等它出现（发布刚结束时 latest 可能还是旧的）"""
    for attempt in range(1, RETRY_TIMES + 1):
        indexed = {source: _index(source) for source in RELEASE_SOURCES}
        if expect is None or all(
            versions_index.find(indexed[source], expect) is not None for source in RELEASE_SOURCES
        ):
            return indexed
        if attempt < RETRY_TIMES:
            warning(f"线上索引尚未收录 {expect}（第 {attempt}/{RETRY_TIMES} 次），{RETRY_DELAY} 秒后重试")
            time.sleep(RETRY_DELAY)
    raise BackfillError(f"线上索引在 {RETRY_TIMES} 次尝试后仍未收录 {expect}")


def _digests(source: Source, version: Version) -> dict[str, str]:
    """该源该版本 Release 里每个附件名对应的 sha256"""
    if source is Source.GITHUB:
        return gh.release_assets(GITHUB_REPO, version.to_tag())
    if source is Source.CNB:
        return cnb.release_assets(CNB_REPO, version.to_tag())
    raise AssertionError(source)


def _manifest(source: Source, version: Version) -> dict[str, Any]:
    """该源该版本的清单内容"""
    name = Manifest.name(source)
    if source is Source.GITHUB:
        body = gh.download_asset(GITHUB_REPO, name, tag=version.to_tag())
        try:
            payload: Any = json.loads(body)
        except json.JSONDecodeError as e:
            raise BackfillError(f"[{source.value}] {version} 的 {name} 不是合法 JSON: {e}") from e
    elif source is Source.CNB:
        payload = cnb.release_asset_json(CNB_REPO, version.to_tag(), name)
    else:
        raise AssertionError(source)
    if not isinstance(payload, dict):
        raise BackfillError(f"[{source.value}] {version} 的 {name} 不是对象")
    return payload


def _payloads(manifest: dict[str, Any]) -> Iterator[tuple[str, str, str]]:
    """清单里的产物：(路径标签, 附件名, sha256)"""
    platforms = manifest.get("platforms")
    if not isinstance(platforms, dict):
        raise BackfillError("清单缺少 platforms 对象")
    for os_name, arches in platforms.items():
        for arch, kinds in (arches or {}).items():
            for kind, payload in (kinds or {}).items():
                url = payload.get("url") if isinstance(payload, dict) else None
                digest = payload.get("sha256") if isinstance(payload, dict) else None
                if isinstance(url, str) and isinstance(digest, str):
                    yield f"{os_name}/{arch}/{kind}", url.rsplit("/", 1)[-1], digest


def _ensure_same(indexed: dict[Source, list[VersionIndex]]) -> None:
    """两源索引是同一份字节上传的，内容必须逐条相同"""
    left_source, right_source = RELEASE_SOURCES
    left = {str(entry.version): entry.to_dict() for entry in indexed[left_source]}
    right = {str(entry.version): entry.to_dict() for entry in indexed[right_source]}
    if left == right:
        return

    only = sorted(set(left) ^ set(right))
    if only:
        raise BackfillError(f"两源索引的版本集合不同：{'、'.join(only)}")
    differing = sorted(version for version in left if left[version] != right[version])
    raise BackfillError(f"两源索引内容不同：{'、'.join(differing)}")


def _verify(expect: Version, indexed: dict[Source, list[VersionIndex]]) -> None:
    """发布后自检：索引已收录该版本，且清单、产物、索引三方的摘要一致"""
    problems: list[str] = []
    for source in RELEASE_SOURCES:
        label = f"[{source.value}] {expect}"
        entry = versions_index.find(indexed[source], expect)
        if entry is None:
            raise BackfillError(f"{label} latest 索引里没有该版本")

        digest = entry.manifests.get(source)
        if digest is None:
            problems.append(f"{label} 索引没有该源摘要")
            continue

        assets = _digests(source, expect)
        name = Manifest.name(source)
        if assets.get(name) != digest.sha256:
            problems.append(f"{label} {name}: 平台 {assets.get(name) or '缺失'} != 索引 {digest.sha256}")
            continue

        for item, file_name, sha256 in _payloads(_manifest(source, expect)):
            if assets.get(file_name) != sha256:
                problems.append(f"{label} {item}: 平台 {assets.get(file_name) or '缺失'} != 清单 {sha256}")

    if problems:
        raise BackfillError("\n".join(problems))


def _report_local(reconciled: versions_index.Reconciled) -> None:
    """本地独有只提示不拦：待发布版本的 severity 占位是设计内状态"""
    if reconciled.kept:
        warning("以下版本线上索引里没有，按本地原样保留：" + "、".join(str(version) for version in reconciled.kept))


def _run(args: argparse.Namespace) -> None:
    expect = Version.parse(args.expect) if args.expect else None

    indexed = _indexes(expect)
    _ensure_same(indexed)
    info("线上索引: " + "、".join(f"{source.value} {len(indexed[source])} 个版本" for source in RELEASE_SOURCES))

    if expect is not None:
        _verify(expect, indexed)
        success(f"线上 {expect} 的清单、产物与索引一致")
        return

    local = versions_index.read(VERSIONS_INDEX_SOURCE_PATH)
    reconciled = versions_index.reconcile(indexed[Source.GITHUB], local)
    _report_local(reconciled)
    if not reconciled.added and not reconciled.changed:
        success("仓库索引已与线上一致，未改动")
        return

    summary = f"新增 {len(reconciled.added)} 个版本 / 更新 {len(reconciled.changed)} 个版本"
    if args.check:
        detail = "、".join(str(version) for version in [*reconciled.added, *reconciled.changed])
        raise BackfillError(f"仓库索引落后线上：{summary}（{detail}）；跑一次 just backfill 同步")

    branch = metadata.ref_name()
    if branch in ("detached", *LONG_LIVED_BRANCHES):
        raise BackfillError(f"不允许在 {branch} 上执行回填")

    try:
        _ = versions_index.write(VERSIONS_INDEX_SOURCE_PATH, reconciled.entries)
    except OSError as e:
        raise BackfillError(f"写入 {VERSIONS_INDEX_SOURCE_PATH} 失败: {e}") from e
    success(f"已同步 {VERSIONS_INDEX_SOURCE_PATH.name}：{summary}")


def main() -> int:
    try:
        _run(parse_args())
    except (BackfillError, VersionError, gh.GhError, cnb.CnbError, versions_index.VersionIndexError) as e:
        error(str(e))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
