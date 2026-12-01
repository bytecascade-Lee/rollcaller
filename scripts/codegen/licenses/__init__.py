#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
第三方许可证清单

调用时机：
    开发、构建前
"""

from common.constant.paths import THIRD_PARTY_NOTICES_PATH
from common.logger import info, success
from util.fs import write_if_changed

from .components import load_node, load_rust
from .render import render
from .scan import collect_texts


def generate() -> None:
    """
    收集前后端两侧的第三方组件，渲染并写入帮助窗口的第三方许可证

    :raise NoticesError: 有组件声明不出可判定的许可证，或有许可证找不到正文
    """
    rust = load_rust()
    node = load_node()
    info(f"收集到第三方组件共 {(lr := len(rust)) + (lf := len(node))} 个，其中包括 Rust {lr} 个，Node.js {lf} 个")

    roots = [component.root for component in [*rust, *node]]
    content = render(rust, node, collect_texts(roots))
    if write_if_changed(THIRD_PARTY_NOTICES_PATH, content):
        size = THIRD_PARTY_NOTICES_PATH.stat().st_size / 1024
        success(f"已生成第三方许可证帮助文档 {str(THIRD_PARTY_NOTICES_PATH)!r}，大小为 {size:.3f} KB")
    else:
        info(f"第三方许可证帮助文档 {str(THIRD_PARTY_NOTICES_PATH)!r} 无变化，未执行写入操作")
