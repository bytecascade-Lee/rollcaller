#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
从两个域的声明生成 TypeScript 导航入口

调用时机：
    开发、构建前
"""

from pathlib import Path

from common.constant.paths import (
    FRONTEND_APP_ENTRIES_PATH,
    FRONTEND_APP_META_PATH,
    FRONTEND_HELP_ENTRIES_PATH,
    FRONTEND_HELP_META_PATH,
    FRONTEND_ROUTING_DIR,
)
from common.logger import info, success
from util.fs import write_if_changed

from .app import render as render_app
from .handle import check_handles, handle_of, join_handle
from .help import doc_sources, scan_anchors
from .help import render as render_help
from .nodes import Node, check_parents, read_nodes


def _read_tree(meta_path: Path) -> dict[str, Node]:
    """读一张节点表，并校验父链"""
    nodes = read_nodes(meta_path)
    check_parents(nodes)
    return nodes


def generate() -> None:
    """
    读取两张节点表与各文档锚点，渲染并写入两份生成物

    :raise RoutingError: 声明本身不合法（节点表结构、句柄重名、载荷语法、锚点格式等）
    """
    app_nodes = _read_tree(FRONTEND_APP_META_PATH)
    # 句柄唯一性必须在生成前查：同一域内重名会静默覆盖成一条
    check_handles([(handle_of(name), f"节点 `{name}`") for name in app_nodes])

    help_nodes = _read_tree(FRONTEND_HELP_META_PATH)
    help_anchors: dict[str, list[str]] = {}
    help_pairs: list[tuple[str, str]] = []
    for doc in help_nodes:
        mds = doc_sources(doc)
        if not mds:
            continue
        anchors = scan_anchors(mds)
        help_anchors[doc] = anchors
        help_pairs.append((handle_of(doc), f"文档 `{doc}`"))
        for anchor in anchors:
            help_pairs.append((join_handle(handle_of(doc), handle_of(anchor)), f"`{doc}` 的锚点 `{anchor}`"))
    check_handles(help_pairs)

    app_written = write_if_changed(FRONTEND_APP_ENTRIES_PATH, render_app(app_nodes))
    help_written = write_if_changed(FRONTEND_HELP_ENTRIES_PATH, render_help(help_nodes, help_anchors))

    app_roots = sum(1 for node in app_nodes.values() if node.parent is None)
    payload_count = sum(1 for node in app_nodes.values() if node.payload is not None)
    anchor_count = sum(len(anchors) for anchors in help_anchors.values())
    app_label = FRONTEND_APP_ENTRIES_PATH.relative_to(FRONTEND_ROUTING_DIR).as_posix()
    help_label = FRONTEND_HELP_ENTRIES_PATH.relative_to(FRONTEND_ROUTING_DIR).as_posix()

    outputs = (
        (app_label, app_written, f"{len(app_nodes)} 个入口 / {app_roots} 个根 / {payload_count} 个带载荷"),
        (help_label, help_written, f"{len(help_anchors)} 篇文档 / {anchor_count} 个锚点"),
    )
    for label, written, detail in outputs:
        if written:
            success(f"已生成 routing/{label}（{detail}）")
        else:
            info(f"routing/{label} 无变化，未写盘（{detail}）")
