#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
SPDX 表达式 -> 需要遵守的许可 id
"""

import re

from .rules import LICENSE_PREFERENCE

#: 表达式里的许可 id
_IDENT_RE = re.compile(r"[A-Za-z0-9][A-Za-z0-9.+-]*")
#: SPDX 表达式里的关键字
_KEYWORDS = frozenset({"AND", "OR", "WITH"})
#: 视同"没有声明"的占位值
_DECLARED_NOTHING = frozenset({"", "unknown", "unlicensed", "none", "see license"})


def _unwrap(expression: str) -> str:
    """剥掉整体包裹的括号：`(MPL-2.0 OR Apache-2.0)` -> `MPL-2.0 OR Apache-2.0`"""
    while expression.startswith("(") and expression.endswith(")"):
        depth = 0
        for index, char in enumerate(expression):
            depth += 1 if char == "(" else (-1 if char == ")" else 0)
            if depth == 0 and index != len(expression) - 1:
                return expression
        expression = expression[1:-1].strip()
    return expression


def _split_top(expression: str, separator: str) -> list[str]:
    """按不在括号内的 `separator` 切分"""
    parts: list[str] = []
    depth = 0
    start = 0
    index = 0
    while index < len(expression):
        char = expression[index]
        if char == "(":
            depth += 1
        elif char == ")":
            depth = max(depth - 1, 0)
        elif depth == 0 and expression.startswith(separator, index):
            parts.append(expression[start:index])
            index += len(separator)
            start = index
            continue
        index += 1
    parts.append(expression[start:])
    return [part.strip() for part in parts if part.strip()]


def _all_ids(expression: str) -> tuple[str, ...]:
    """把表达式里出现的许可 id 全取出来"""
    return tuple(dict.fromkeys(token for token in _IDENT_RE.findall(expression) if token not in _KEYWORDS))


def license_ids(declaration: str) -> tuple[str, ...]:
    """许可声明 -> 需要遵守的许可 id"""
    expression = _unwrap(" ".join(declaration.replace("/", " OR ").split()))
    if not expression or expression.lower() in _DECLARED_NOTHING:
        return ()
    if " AND " in expression or " WITH " in expression:
        return _all_ids(expression)

    alternatives = [_unwrap(alternative) for alternative in _split_top(expression, " OR ")]
    for wanted in LICENSE_PREFERENCE:
        if wanted in alternatives:
            return (wanted,)
    for alternative in alternatives:
        if _IDENT_RE.fullmatch(alternative):
            return (alternative,)
    return _all_ids(expression)
