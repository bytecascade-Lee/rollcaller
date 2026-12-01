#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
licenses 域的错误
"""


class NoticesError(Exception):
    """依赖的许可证无法判定，或找不到某个许可证的正文"""
