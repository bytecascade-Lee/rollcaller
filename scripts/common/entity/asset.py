#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
产物实体
"""

from dataclasses import dataclass
from pathlib import Path
from typing import Any

from common.entity.target import Target
from common.entity.version import Version
from common.enums.kind import Kind
from util.str_format import join_repr

RECORD_PREFIX = "artifacts-"
RECORD_SUFFIX = ".jsonl"

# 记录里的全部字段
_RECORD_FIELDS = frozenset({"version", "target", "os", "arch", "kind", "style", "file"})


class AssetRecordError(Exception):
    """产物记录不满足契约：字段缺失、枚举不认识、文件名与载荷不匹配"""


@dataclass(frozen=True, slots=True)
class AssetRecord:
    """一条产物记录"""

    version: Version
    target: Target
    kind: Kind
    file_name: str

    def __post_init__(self) -> None:
        if not isinstance(self.version, Version):
            raise AssetRecordError(f"产物记录的 version 类型必须是 Version: {self.version!r}")
        if not isinstance(self.target, Target):
            raise AssetRecordError(f"产物记录的 target 类型必须是 Target: {self.target!r}")
        if not isinstance(self.kind, Kind):
            raise AssetRecordError(f"产物记录的 kind 类型必须是 Kind: {self.kind!r}")

        name = self.file_name.strip()
        if not name:
            raise AssetRecordError("产物记录的 file 不能为空")
        if Path(name).name != name:
            raise AssetRecordError(f"产物记录的 file 只能是文件名，不能带目录: {name!r}")
        suffix = self.kind.suffix(self.target.os)
        if not name.endswith(suffix):
            raise AssetRecordError(
                f"产物 {name!r} 与载荷 {self.kind.key!r} 不匹配：{self.target.os.value!r} 上该载荷应以 {suffix!r} 结尾"
            )
        object.__setattr__(self, "file_name", name)

    @staticmethod
    def name(target: Target) -> str:
        """记录文件名：artifacts-<triple>.jsonl，一个目标一份，合并上传时不会互相覆盖"""
        return f"{RECORD_PREFIX}{target.triple}{RECORD_SUFFIX}"

    def to_dict(self) -> dict[str, str]:
        """转为一行 JSON：显式写出 os / arch / style，读侧据此反查三元组与载荷"""
        return {
            "version": str(self.version),
            "target": self.target.triple,
            "os": self.target.os.value,
            "arch": self.target.arch.value,
            "kind": str(self.kind),
            "style": self.kind.style.value,
            "file": self.file_name,
        }

    @classmethod
    def from_dict(cls, data: object, label: str) -> "AssetRecord":
        """从一行 JSON 构造，未知字段与未知枚举报错"""
        if not isinstance(data, dict):
            raise AssetRecordError(f"{label}: 产物记录必须是对象: {data!r}")
        unknown = sorted(set(data) - _RECORD_FIELDS)
        if unknown:
            raise AssetRecordError(f"{label}: 产物记录出现未知字段 {join_repr(unknown)}")
        missing = sorted(_RECORD_FIELDS - set(data))
        if missing:
            raise AssetRecordError(f"{label}: 产物记录缺少字段 {join_repr(missing)}")

        raw_target = _require_str(data["target"], "target", label)
        raw_kind = _require_str(data["kind"], "kind", label)
        raw_version = _require_str(data["version"], "version", label)
        raw_file = _require_str(data["file"], "file", label)

        target = Target(raw_target)
        kind = _parse_kind(raw_kind, label)

        # os / arch / style 都是派生值，写进记录只为可读；这里反过来当一致性检查用
        _require_equal(data["os"], target.os.value, "os", label)
        _require_equal(data["arch"], target.arch.value, "arch", label)
        _require_equal(data["style"], kind.style.value, "style", label)

        return cls(version=Version.parse(raw_version), target=target, kind=kind, file_name=raw_file)


def _require_str(raw: object, field: str, label: str) -> str:
    """取一个字符串字段，非字符串直接报错"""
    if not isinstance(raw, str):
        raise AssetRecordError(f"{label}: {field} 必须是字符串: {raw!r}")
    return raw


def _parse_kind(raw: str, label: str) -> Kind:
    """按 Kind 的 key 解析"""
    for kind in Kind:
        if kind.key == raw:
            return kind
    raise AssetRecordError(f"{label}: 未知的载荷类型 {raw!r}，可选值为 {join_repr(k.key for k in Kind)}")


def _require_equal(raw: Any, derived: str, field: str, label: str) -> None:
    """记录的派生字段必须与 target / kind 推导出的值一致"""
    if raw != derived:
        raise AssetRecordError(f"{label}: 记录里的 {field} 是 {raw!r}，但按 target / kind 推导应为 {derived!r}")


@dataclass(frozen=True, slots=True)
class Asset:
    """待发布产物：目标 + 载荷类型 + 本地路径"""

    target: Target
    kind: Kind
    path: Path
