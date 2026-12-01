#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
help 域：从各文档 md 的 `{#锚点}` 派生深链地址
"""

import re
from collections.abc import Mapping
from pathlib import Path

from common.constant.paths import PROJECT_BASE_DIR, RESOURCES_HELP_DIR
from common.logger import warning

from .errors import RoutingError
from .handle import handle_of, join_handle
from .header import HEADER
from .nodes import Node

#: help 窗口在地址里的 host
HELP_HOST = "help"

#: 应用内地址前缀，与 `frontend/src/lib/routing/address.ts` 的 `ROUTE_PREFIX` 一致
ROUTE_PREFIX = "#/"

#: 标题锚点声明 `## 标题 {#kebab-name}`
_ANCHOR_RE = re.compile(r"\{#([A-Za-z0-9_-]+)}")
#: 锚点语法：小写字母数字，单连字符分隔（与 `helpAddress.ts` 的 `KEBAB_RE` 一致）
_KEBAB_RE = re.compile(r"^[a-z0-9]+(?:-[a-z0-9]+)*$")


def doc_sources(doc: str) -> list[Path]:
    """一篇文档的 md 源，`resources/help/<id>/` 目录，或仓库根各查一次"""
    doc_dir = RESOURCES_HELP_DIR / doc
    if doc_dir.is_dir():
        mds = sorted(doc_dir.glob("*.md"))
        if not mds:
            warning(f"帮助文档目录 `resources/help/{doc}/` 里没有 md，该节点不会生成句柄")
        return mds

    root_file = PROJECT_BASE_DIR / doc
    return [root_file] if root_file.is_file() else []


def scan_anchors(mds: list[Path]) -> list[str]:
    """
    扫描一篇文档所有 md 源里的锚点声明，按首次出现的顺序取并集

    :raise RoutingError: 锚点不是 kebab-case
    """
    anchors: list[str] = []
    for md in mds:
        rel = md.relative_to(PROJECT_BASE_DIR).as_posix()
        for anchor in _ANCHOR_RE.findall(md.read_text(encoding="utf-8")):
            if not _KEBAB_RE.match(anchor):
                raise RoutingError(f"{rel} 里的锚点 `{anchor}` 不是 kebab-case，无法进地址")
            if anchor not in anchors:
                anchors.append(anchor)
    return anchors


def render(nodes: Mapping[str, Node], anchors: Mapping[str, list[str]]) -> str:
    """
    渲染 help 深链表

    :raise RoutingError: 一篇文档都找不到 md 源
    """
    lines: list[str] = []
    skipped: list[str] = []

    for doc in nodes:
        if doc not in anchors:
            skipped.append(doc)
            continue
        lines.append(f'  {handle_of(doc)}: "{ROUTE_PREFIX}{HELP_HOST}/{doc}"')
        for anchor in anchors[doc]:
            handle = join_handle(handle_of(doc), handle_of(anchor))
            lines.append(f'  {handle}: "{ROUTE_PREFIX}{HELP_HOST}/{doc}/{anchor}"')

    if not lines:
        raise RoutingError("没有一篇文档能找到 md 源，HelpRoute 会生成空表")

    note = ""
    if skipped:
        note = "// 未生成句柄的节点，既无 resources/help/<id>/ 目录、也无仓库根同名文件：" + ", ".join(skipped) + "\n"

    body = ",\n".join(lines)
    return f"""{HEADER}// source: frontend/src/lib/resources/help/meta.json + *.md

/**
 * 帮助窗口的深链地址：句柄 -> 完整地址（`#/help/<文档>[/<锚点>]`）
 *
 * 与本文件同级的 `AppEntry` 语义不同，值不是「入口名」而是**地址本身**。
 *
 * 由 `help/meta.json` 的文档树与各文档 md 里的 `{{#锚点}}` 派生，
 * 文档级句柄为文档名、锚点级句柄为文档名 + 锚点名。
 */
{note}export const HelpRoute = {{
{body}
}} as const satisfies Record<string, `#/help/${{string}}`>;
"""
