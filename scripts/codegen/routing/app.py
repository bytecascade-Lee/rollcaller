#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
app 域：host + 每个入口的载荷类型 + 句柄表 + 父表
"""

import json
from collections.abc import Mapping

from .errors import RoutingError
from .handle import IDENT_RE, handle_of
from .header import HEADER
from .nodes import Node

#: app 窗口在地址里的 host
APP_HOST = "app"

#: 载荷类型语法里直接认作 TS 原语的标识符；其余标识符一律当成 `$types` 里的类型名
PAYLOAD_PRIMITIVES = frozenset({"string", "number", "boolean"})


def payload_type(spec: object, where: str) -> tuple[str, set[str]]:
    """
    载荷声明 -> `(TS 类型文本, 其中用到的 $types 类型名)`

    :param where: 出错信息里的位置说明
    :raise RoutingError: 声明超出上述三条规则
    """
    if isinstance(spec, str):
        if spec in PAYLOAD_PRIMITIVES:
            return spec, set()
        if not IDENT_RE.match(spec):
            raise RoutingError(f"{where} 的 payload 类型 `{spec}` 不是合法标识符")
        return spec, {spec}

    if isinstance(spec, list):
        if len(spec) != 1:
            raise RoutingError(f'{where} 的 payload 数组必须恰好一个元素（`["number"]` 表示 `number[]`）')
        text, refs = payload_type(spec[0], where)
        return f"{text}[]", refs

    if isinstance(spec, dict):
        if not spec:
            raise RoutingError(f"{where} 的 payload 对象不能为空")
        fields: list[str] = []
        refs: set[str] = set()
        for field, value in spec.items():
            if not IDENT_RE.match(field):
                raise RoutingError(f"{where} 的 payload 字段 `{field}` 不是合法标识符")
            text, field_refs = payload_type(value, where)
            fields.append(f"{field}: {text}")
            refs |= field_refs
        return "{ " + "; ".join(fields) + " }", refs

    raise RoutingError(f"{where} 的 payload 只能是字符串、单元素数组或对象")


def render(nodes: Mapping[str, Node]) -> str:
    """渲染 app 入口表"""
    refs: set[str] = set()
    payloads: list[str] = []
    for name, node in nodes.items():
        if node.payload is None:
            payloads.append(f'  "{name}": undefined')
            continue
        text, node_refs = payload_type(node.payload, f"节点 `{name}`")
        payloads.append(f'  "{name}": {text}')
        refs |= node_refs

    handles = ",\n".join(f'  {handle_of(name)}: "{name}"' for name in nodes)
    parents = ",\n".join(f'  "{name}": {json.dumps(node.parent)}' for name, node in nodes.items())
    payload_block = "\n".join(payloads)

    # `WindowKind` 始终要进来：`APP_HOST` 标成这个枚举，与 Rust 侧的窗口名同源
    type_names = ", ".join(sorted(refs | {"WindowKind"}))
    imports = f'import type {{{type_names}}} from "$types";\n\n'

    return f"""{HEADER}// source: frontend/src/lib/resources/app/meta.json

{imports}/** host —— 与 Rust 的 `WindowKind` 同源；写错即编译错误 */
export const APP_HOST: WindowKind = "{APP_HOST}";

/**
 * 每个入口的载荷：`undefined` 表示该入口不消费载荷。
 *
 * 由 `app/meta.json` 节点的 `payload` 键派生；只允许能 JSON 序列化的形状。
 */
export interface AppEntryPayload {{
{payload_block}
}}

/** 入口名 */
export type AppEntryId = keyof AppEntryPayload;

/**
 * 入口句柄
 */
export const AppEntry = {{
{handles}
}} as const satisfies Record<string, AppEntryId>;

/** 入口 -> 父入口；null 表示卡片 */
export const APP_ENTRY_PARENT = {{
{parents}
}} as const satisfies Record<AppEntryId, AppEntryId | null>;
"""
