#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
CPU 架构类型
"""

import platform
from enum import StrEnum


class ArchTypeError(Exception):
    """arch 无法解析：未识别的CPU 架构类型"""

    pass


class Arch(StrEnum):
    """CPU 架构"""

    X86_64 = "x86_64"
    ARM64 = "arm64"

    @classmethod
    def parse(cls, raw: str) -> "Arch | None":
        token = raw.strip().lower()
        if token in {"x86_64", "x64", "amd64"}:
            return cls.X86_64
        if token in {"arm64", "aarch64"}:
            return cls.ARM64
        return None

    @classmethod
    def current(cls) -> "Arch":
        """本机 CPU 架构"""
        machine = platform.machine()
        arch = cls.parse(machine)
        if arch is None:
            raise ArchTypeError(f"无法识别的 CPU 架构: platform.machine()={machine!r}")
        return arch

    @property
    def label(self) -> str:
        """面向用户的架构名，用于发布页正文"""
        match self:
            case Arch.X86_64:
                return "x64"
            case Arch.ARM64:
                return "ARM64"
            case _ as unreachable:
                raise AssertionError(unreachable)
