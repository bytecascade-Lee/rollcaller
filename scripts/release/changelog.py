#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
CHANGELOG 章节抽取
"""

from common.constant.paths import CHANGELOG_PATH
from common.entity.version import Version
from release import section


def extract(version: Version) -> str:
    """从 CHANGELOG.md 提取 '## <version> {}' 章节"""
    return section.extract(CHANGELOG_PATH, version, "变更记录")
