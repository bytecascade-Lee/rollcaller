#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
routing 域的声明错误
"""


class RoutingError(Exception):
    """声明本身不合法：节点表结构、句柄重名、载荷语法、锚点格式"""
