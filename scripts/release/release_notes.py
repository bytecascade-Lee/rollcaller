#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
清单用的发布说明文本

只有两个出口用到这里的字符串，且都进 `latest-*.json` 的 `releaseNotes`（应用内更新弹窗渲染）：

    - `extract()`：`RELEASE_NOTES.md` 的版本章节原文，面向用户、体量可控
    - `local_marker()`：本地联调发布的一行占位，不依赖 RELEASE_NOTES.md

发布页正文（GitHub / CNB）由 `release/release_body.py` 另行渲染，不读本模块。
"""

from common.constant.paths import RELEASE_NOTES_PATH
from common.entity.version import Version
from release import section
from release.local import LocalBuild


def extract(version: Version) -> str:
    """从 RELEASE_NOTES.md 提取 '## <version> {}' 章节"""
    return section.extract(RELEASE_NOTES_PATH, version, "版本发布说明")


def local_marker(build: LocalBuild) -> str:
    """本地构建的占位文本：只用于联调，写明非正式版本，避免被当成发布说明"""
    return f"本地测试发布 {build.version}，仅供联调，非正式版本。"


def draft_marker(version: Version) -> str:
    """草稿发布的清单占位：草稿对客户端不可见，但清单里的 releaseNotes 仍必须非空"""
    return f"草稿发布 {version}"
