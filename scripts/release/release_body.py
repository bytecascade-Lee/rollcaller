#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
发布页正文渲染
"""

from collections.abc import Sequence
from datetime import datetime

from cli import git
from common.entity.asset import Asset
from common.entity.version import Version
from common.enums.arch import Arch
from common.enums.kind import Kind, KindStyle
from common.enums.os import OS
from common.enums.severity import Severity
from common.enums.source import Source
from common.logger import warning
from release import urls
from util.time import format_to_iso_8601

# 正文长度守护：GitHub 正文上限约 12.5 万字符，CNB 未见限制；这里留足余量
BODY_WARN_CHARS = 32_000
BODY_MAX_CHARS = 120_000

# 表格单元格里多个产物之间的分隔：GFM 中裸竖线会拆单元格，必须转义
_KIND_SEPARATOR = " \\| "
_EMPTY_CELL = "—"

_DRAFT_NOTICE = "> ⚠️ 本版本为草稿发布，发布说明待补充。"

_FOOTER = "> 遇到问题请在 [issue]({url}) 反馈，并附上「构建信息」中的提交号。"

# 便携版不自带运行时，正文里指向微软官方下载页（与 README「下载安装」一致）
_WEBVIEW2_URL = "https://developer.microsoft.com/zh-cn/microsoft-edge/webview2/#download-section"

# CHANGELOG 的分节标题 -> 摘要里的中文名；未登记的标题不进摘要（正文仍原样保留）
_SECTION_LABELS = {
    "breaking changes": "破坏性变更",
    "added": "新增",
    "changed": "变更",
    "fixed": "修复",
    "removed": "移除",
}


class ReleaseBodyError(Exception):
    """正文无法渲染"""


class ReleaseBodyTooLong(ReleaseBodyError):
    """发布页正文超过平台可接受的长度"""


def render(
    version: Version,
    assets: Sequence[Asset],
    *,
    source: Source,
    severity: Severity,
    publish_date: datetime,
    commit_hash: str,
    notes: str | None,
    changelog: str | None,
    fold_dev_changes: bool = True,
) -> str:
    """渲染一份发布页正文；`notes` 为 None 表示草稿（正文里只留一句待补提示）"""
    if not assets:
        raise ReleaseBodyError("没有产物，无法渲染发布页正文")

    blocks: list[str] = []
    if notes is None:
        blocks.append(_DRAFT_NOTICE)
    blocks.append(_intro(version, assets))
    blocks.append("## 下载\n\n" + _download_table(version, assets, source))
    if notes is not None:
        # 抽取结果保留了标题行后的空行，这里去掉以免与壳的空行叠成两行
        blocks.append("## 本版变化\n\n" + notes.strip())
    blocks.append(
        "## 构建信息\n\n"
        + _build_info(
            version, assets, severity=severity, publish_date=publish_date, commit_hash=commit_hash, source=source
        )
    )
    if changelog:
        blocks.append(_dev_changes(changelog, fold=fold_dev_changes))
    blocks.append(_FOOTER.format(url=urls.issues_url()))

    text = "\n\n".join(blocks) + "\n"
    _guard(text)
    return text


def _intro(version: Version, assets: Sequence[Asset]) -> str:
    """开头一句：适用平台与架构，以及「旧版本可以直接应用内升级」的前提"""
    parts = []
    for os in OS:
        arches = [arch for arch in Arch if any(a.target.os == os and a.target.arch == arch for a in assets)]
        if arches:
            parts.append(f"{os.label}（{'、'.join(arch.label for arch in arches)}）")

    text = f"> 适用平台：{'、'.join(parts)}。"
    if not version.is_prerelease():
        text += "已在运行的旧版本可直接通过应用内更新完成升级。"
    return text


def _download_table(version: Version, assets: Sequence[Asset], source: Source) -> str:
    """平台 × 架构 矩阵，格子内是该平台上该架构的全部产物直链"""
    cells: dict[Arch, dict[OS, dict[Kind, Asset]]] = {}
    for asset in assets:
        cells.setdefault(asset.target.arch, {}).setdefault(asset.target.os, {})[asset.kind] = asset

    oses = [os for os in OS if any(os in row for row in cells.values())]
    header = ["架构", *(os.label for os in oses)]
    lines = [
        "| " + " | ".join(header) + " |",
        "|" + "|".join([":--"] * len(header)) + "|",
    ]
    for arch in Arch:
        if arch not in cells:
            continue
        row = [arch.label]
        for os in oses:
            payloads = cells.get(arch, {}).get(os, {})
            links = [
                f"[{kind.label}]({urls.asset_url(source, version, payloads[kind].path.name)})"
                for kind in Kind
                if kind in payloads
            ]
            row.append(_KIND_SEPARATOR.join(links) or _EMPTY_CELL)
        lines.append("| " + " | ".join(row) + " |")

    notes = _download_notes(assets)
    return "\n".join(lines) + ("\n\n" + "\n".join(f"- {note}" for note in notes) if notes else "")


def _download_notes(assets: Sequence[Asset]) -> list[str]:
    """表格下方的一两句取舍说明：只在确有该形态 / 多个架构时才出现"""
    styles = {asset.kind.style for asset in assets}
    oses = {asset.target.os for asset in assets}
    arches = {asset.target.arch for asset in assets}

    notes: list[str] = []
    if KindStyle.SETUP in styles and KindStyle.PORTABLE in styles and OS.WINDOWS in oses:
        notes.append(
            f"安装版会在安装过程中引导安装 WebView2 运行时；便携版解压即用，需自行[下载安装]({_WEBVIEW2_URL})。"
        )
    if Arch.X86_64 in arches and Arch.ARM64 in arches:
        notes.append(f"{Arch.ARM64.label} 仅适用于采用 ARM 处理器的设备，其余设备请选择 {Arch.X86_64.label}。")
    return notes


def _build_info(
    version: Version,
    assets: Sequence[Asset],
    *,
    severity: Severity,
    publish_date: datetime,
    commit_hash: str,
    source: Source,
) -> str:
    """构建信息小表：只放能自证、且反馈问题用得上的字段"""
    targets = list(dict.fromkeys(asset.target.triple for asset in assets))
    rows = [
        ("标签", f"`{version.to_tag()}`"),
        ("提交", f"[`{commit_hash[git.ABBREVIATED_HASH_SLICE]}`]({urls.commit_url(source, commit_hash)})"),
        ("构建目标", "、".join(f"`{triple}`" for triple in targets)),
        ("更新级别", severity.label),
        ("发布时间", f"`{format_to_iso_8601(publish_date)}`"),
    ]
    lines = ["| 项 | 值 |", "|:--|:--|", *(f"| {name} | {value} |" for name, value in rows)]
    return "\n".join(lines)


def _dev_changes(changelog: str, *, fold: bool) -> str:
    """开发者变更，默认折叠"""
    content = changelog.strip()
    if not fold:
        return "## 开发者变更\n\n" + content
    summary = _dev_summary(content)
    return f"## 开发者变更\n\n<details>\n<summary>{summary}</summary>\n\n{content}\n\n</details>"


def _dev_summary(changelog: str) -> str:
    """折叠条的标题"""
    tally: dict[str, int] = {}
    current: str | None = None
    for line in changelog.splitlines():
        if line.startswith("### "):
            current = _SECTION_LABELS.get(line[4:].strip().lower())
            continue
        if current is not None and line.startswith("- "):
            tally[current] = tally.get(current, 0) + 1

    counts = " / ".join(f"{name} {count}" for name, count in tally.items())
    return f"展开完整变更记录（{counts}）" if counts else "展开完整变更记录"


def _guard(text: str) -> None:
    """长度守护，超过建议值告警，超过硬上限直接失败"""
    size = len(text)
    if size > BODY_MAX_CHARS:
        raise ReleaseBodyTooLong(f"发布页正文 {size} 个字符，超过上限 {BODY_MAX_CHARS}；请精简 CHANGELOG 章节")
    if size > BODY_WARN_CHARS:
        warning(f"发布页正文 {size} 个字符，已超过建议上限 {BODY_WARN_CHARS}")
