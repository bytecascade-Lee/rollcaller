#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
句柄：kebab-case 名字 -> camelCase 代码标识符
"""

import re
from collections.abc import Sequence

from .errors import RoutingError

IDENT_RE = re.compile(r"^[A-Za-z_$][A-Za-z0-9_$]*$")


def handle_of(name: str) -> str:
    """名字 -> 代码句柄：`edit-student` -> `editStudent`，`RELEASE_NOTES.md` -> `releaseNotes`"""
    stem = re.sub(r"\.[A-Za-z0-9]+$", "", name)
    head, *rest = re.split(r"[-_]+", stem)
    return head.lower() + "".join(part[:1].upper() + part[1:].lower() for part in rest)


def join_handle(prefix: str, suffix: str) -> str:
    """两级句柄拼一级：`quick-start` + `install-app` -> `quickStartInstallApp`"""
    return prefix + suffix[:1].upper() + suffix[1:]


def check_handles(pairs: Sequence[tuple[str, str]]) -> None:
    """
    句柄必须合法且互不相同，否则生成出来的 TS 会静默互相覆盖

    :param pairs: `(句柄, 来源说明)`，两个域各自查一遍
    :raise RoutingError: 句柄不是合法标识符，或与已有句柄重名
    """
    owner: dict[str, str] = {}
    for handle, source in pairs:
        if not IDENT_RE.match(handle):
            raise RoutingError(f"{source} 推不出合法的代码句柄（得到 `{handle}`）")
        if handle in owner:
            raise RoutingError(
                f"{source} 与 {owner[handle]} 推出同一个句柄 `{handle}`，请改名使其在去掉连字符后仍可区分"
            )
        owner[handle] = source
