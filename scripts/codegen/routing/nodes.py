#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
节点表
"""

import json
from dataclasses import dataclass
from pathlib import Path

from .errors import RoutingError

#: 声明里的 `payload` 字段名
PAYLOAD_KEY = "payload"


@dataclass(frozen=True, slots=True)
class Node:
    """一个入口 / 一篇文档的声明"""

    name: str
    parent: str | None
    payload: object | None


def read_nodes(meta_path: Path) -> dict[str, Node]:
    """
    读取一张节点表，返回 `{节点名: Node}`

    :raise RoutingError: 文件不存在、不是合法 JSON、`nodes` 缺失或节点形状不对
    """
    if not meta_path.exists():
        raise RoutingError(f"节点表不存在: {meta_path}")

    try:
        raw = json.loads(meta_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        raise RoutingError(f"节点表不是合法 JSON: {e}") from e

    nodes = raw.get("nodes")
    if not isinstance(nodes, dict) or not nodes:
        raise RoutingError(f"{meta_path.name} 缺少非空的 `nodes` 对象")

    out: dict[str, Node] = {}
    for name, node in nodes.items():
        if not isinstance(node, dict):
            raise RoutingError(f"节点 `{name}` 必须是对象")
        if "parentId" not in node:
            raise RoutingError(f"节点 `{name}` 缺少 `parentId`（根节点写 null）")
        parent = node["parentId"]
        if parent is not None and not isinstance(parent, str):
            raise RoutingError(f"节点 `{name}` 的 `parentId` 必须是字符串或 null")
        out[name] = Node(name=name, parent=parent, payload=node.get(PAYLOAD_KEY))

    return out


def check_parents(nodes: dict[str, Node]) -> None:
    """父必须存在、不能指向自己、不能成环"""
    for node in nodes.values():
        if node.parent is not None and node.parent not in nodes:
            raise RoutingError(f"节点 `{node.name}` 的 parentId `{node.parent}` 不在表中")
        if node.parent == node.name:
            raise RoutingError(f"节点 `{node.name}` 的 parentId 指向自己")

    # 顺着 parentId 往上走，走不到根即为环
    for name in nodes:
        seen: set[str] = set()
        cur: str | None = name
        while cur is not None:
            if cur in seen:
                raise RoutingError(f"`parentId` 链成环，涉及节点 `{cur}`")
            seen.add(cur)
            cur = nodes[cur].parent
