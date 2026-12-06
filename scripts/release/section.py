#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
Markdown 版本章节抽取

`RELEASE_NOTES.md` 与 `CHANGELOG.md` 的标题格式一致，均为 `## <版本号> {#锚点}`，使用相同抽取规则：

    - 存在：必须能匹配到 `^## <版本号>` 开头的标题行
    - 唯一：同一版本号只允许出现一个章节
    - 非空：标题行到下一个 `##` 之间必须有内容，且章节末尾的 `---` 分隔线不属于本章
"""

import re
import textwrap
from pathlib import Path

from common.constant.paths import CHANGELOG_PATH, RELEASE_NOTES_PATH
from common.entity.version import Version
from release.local import LocalBuild


class SectionNotFound(Exception):
    """文件中没有该版本的章节"""


class SectionAmbiguous(Exception):
    """文件中该版本号出现了多个章节"""


class SectionEmpty(Exception):
    """该版本章节存在但没有内容"""


def extract(path: Path, version: Version, label: str) -> str:
    """从 `path` 提取 `## <version>` 章节正文，不含标题行与末尾分隔线"""
    if not path.exists():
        raise SectionNotFound(f"{label}文件 {str(path)!r} 不存在")

    lines = path.read_text(encoding="utf-8").splitlines()
    # 标题行允许带锚点后缀（`## 0.1.0 {#v0-1-0}`）
    pattern = rf"^## {re.escape(str(version))}(?:\s.*)?$"
    matches = [index for index, line in enumerate(lines) if re.match(pattern, line)]

    if len(matches) > 1:
        detail = "、".join(f"第 {index + 1} 行 {lines[index]!r}" for index in matches)
        raise SectionAmbiguous(f"在 {str(path)!r} 中找到 {len(matches)} 个标题 '## {version}'：{detail}")
    if not matches:
        raise SectionNotFound(f"在 {str(path)!r} 中未找到标题 '## {version}'")

    body: list[str] = []
    for line in lines[matches[0] + 1 :]:
        if re.match(r"^##\s", line):
            break
        body.append(line)

    # 章节末尾与下一章之间的分隔线 `---` 不属于本章内容
    text = re.sub(r"\n*-{3,}\s*$", "", "\n".join(body).rstrip()).rstrip()
    if not text:
        raise SectionEmpty(f"在 {str(path)!r} 中标题 '## {version}' 的章节内容为空")
    return text


def extract_changelog(version: Version) -> str:
    return extract(CHANGELOG_PATH, version, "CHANGELOG")


def extract_release_notes(version: Version) -> str:
    return extract(RELEASE_NOTES_PATH, version, "RELEASE_NOTES")


def local_marker(build: LocalBuild) -> str:
    """本地构建的占位文本"""
    return textwrap.dedent(
        f"""
        ## 本地测试发布 · {build.version}

        > **重要提示**
        > 本版本为 **本地构建产物**，仅用于内部联调与功能验证。
        > **禁止**用于生产环境、对外发布或交付客户。

        ---

        ### 版本信息

        | 项目 | 内容 |
        | :--- | :--- |
        | 版本号 | `{build.version}` |
        | 构建类型 | 测试构建（Test Build） |
        | 使用范围 | 内部联调 |
        | 是否正式 | 否 |

        ### 适合用来

        - 前后端接口联调、字段对齐
        - 功能验证与缺陷复现
        - 自动化流水线试跑、回归冒烟

        ### 请不要

        - 不要部署到 **生产 / 预发** 环境
        - 不要作为交付物分发给客户
        - 不要基于此版本打正式 Tag 或写入发布公告

        ---
        """
    ).strip()


def draft_marker(version: Version) -> str:
    """草稿发布的清单占位，草稿对客户端不可见，但清单里的 releaseNotes 仍必须非空"""
    return f"草稿发布 {version}"
