#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
`Component` 列表 → 整份 Markdown
"""

from collections import Counter
from collections.abc import Sequence

from .components import Component
from .errors import NoticesError
from .rules import LICENSE_PREFERENCE


def _normalize_anchor(anchor: str) -> str:
    return anchor.lower().replace(".", "")


def _cell(text: str) -> str:
    return " ".join(text.replace("|", "\\|").split())


def _table(components: Sequence[Component]) -> list[str]:
    """渲染一张组件表"""
    rows = ["| 序号 | 组件 | 版本 | 许可证 | 版权 |", "| --- | --- | --- | --- | --- |"]
    for index, component in enumerate(sorted(components, key=lambda item: (item.name, item.version)), start=1):
        licenses = [f"[{license}](#{_normalize_anchor(license)})" for license in component.licenses]
        licenses_line = " + ".join(licenses)
        rows.append(
            f"| {index} | {_cell(component.name)} | {_cell(component.version)} "
            f"| {licenses_line} | {_cell(component.copyright)} |"
        )
    return rows


def _summary(components: Sequence[Component]) -> list[str]:
    """按主要许可证统计组件数"""
    counts = Counter(component.licenses[0] for component in components)
    rows = ["| 许可证 | 组件数 |", "| --- | ---: |"]
    for license_id, count in sorted(counts.items(), key=lambda item: (-item[1], item[0])):
        rows.append(f"| {license_id} | {count} |")
    return rows


def _text_order(used: Sequence[str]) -> list[str]:
    """许可正文的排列"""
    ordered = [license_id for license_id in LICENSE_PREFERENCE if license_id in used]
    ordered.extend(sorted(set(used) - set(ordered)))
    return ordered


def render(rust: Sequence[Component], frontend: Sequence[Component], texts: dict[str, str]) -> str:
    """拼出整份 Markdown

    :raise NoticesError: 某个用到的许可 id 在所有依赖里均找不到正文
    """
    all_components = [*rust, *frontend]
    used: list[str] = []
    for component in all_components:
        for license_id in component.licenses:
            if license_id not in used:
                used.append(license_id)

    lines = [
        "# 第三方许可证",
        "",
        "本应用包含下列第三方开源组件，各组件的著作权归其作者所有。",
        "",
        "",
        "",
        "## 许可类型汇总",
        "",
        *_summary(all_components),
        "",
        "注：同时适用多个许可证的组件，按其中较宽松的一项计入本表。",
        "",
        "## 组件清单",
        "",
        f"### Rust（{len(rust)} 个） {{#rust}}",
        "",
        *_table(rust),
        "",
        f"### Node.js（{len(frontend)} 个） {{#nodejs}}",
        "",
        *_table(frontend),
        "",
        "## 许可证内容",
        "",
        "同一许可证的正文只列一次；各组件的版权声明见上方清单。",
        "",
    ]

    for license_id in _text_order(used):
        text = texts.get(license_id)
        if text is None:
            raise NoticesError(
                f"许可证 {license_id!r} 的正文没能在任何依赖中找到；"
                f"请按照 SPDX 向 scripts/codegen/licenses/rules.py 的 SIGNATURES 补一条特征串，再重新生成"
            )
        lines.extend([f"### {license_id} {{#{_normalize_anchor(license_id)}}}", "", "```text", text, "```", ""])

    return "\n".join(lines).rstrip("\n") + "\n"
