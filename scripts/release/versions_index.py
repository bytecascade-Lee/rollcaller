#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
versions.json 版本索引文件的读写与合并

索引是裸数组：
```
[
  {
    "version": "0.8.5",
    "severity": "normal",
    "manifests": {
      "github": {
        "sha256": "...",
        "signature": "..."
      },
      "cnb": {
        "sha256": "...",
        "signature": "..."
      }
    }
  },
  {"version": "0.8.2", "severity": "normal"}
]
```
"""

import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from common.entity.version import Version
from common.entity.version_index import ManifestDigest, VersionIndex
from common.enums.severity import Severity
from common.enums.source import Source


class VersionIndexError(Exception):
    """versions.json 解析 / 写入错误"""


def _unique(entries: Sequence[VersionIndex]) -> list[VersionIndex]:
    """按版本字符串去重，后者覆盖前者，保留首次出现的位置"""
    return list({str(entry.version): entry for entry in entries}.values())


def _ordered(entries: Sequence[VersionIndex]) -> list[VersionIndex]:
    """去重并按版本倒序"""
    return sorted(_unique(entries), key=lambda entry: entry.version, reverse=True)


def parse(text: str, label: str = "版本索引") -> list[VersionIndex]:
    """解析索引文本"""
    try:
        raw = json.loads(text)
    except json.JSONDecodeError as e:
        raise VersionIndexError(f"{label} 解析失败: {e}") from e
    return from_raw(raw, label=label)


def from_raw(raw: Any, label: str = "版本索引") -> list[VersionIndex]:
    """解析已解码的裸数组（CNB CLI 直接给出对象，没有可解析的文本）"""
    if not isinstance(raw, list):
        raise VersionIndexError(f"{label} 不是合法的裸数组版本索引")

    try:
        entries = [VersionIndex.from_dict(item) for item in raw]
    except ValueError as e:
        raise VersionIndexError(f"{label} 条目非法: {e}") from e
    return _unique(entries)


def read(path: Path) -> list[VersionIndex]:
    """读取数组索引，重复版本取最后出现的"""
    if not path.is_file():
        raise VersionIndexError(f"版本索引文件不存在: {str(path)!r}")
    return parse(path.read_text(encoding="UTF-8"), label=f"{str(path)!r}")


def write(path: Path, entries: Sequence[VersionIndex]) -> Path:
    """去重后按版本倒序、缩进 4、末行换行、**LF 行尾**写入裸数组索引

    缩进与仓库里那份一致（人工维护时被格式化过），否则每次回填都会重排全文。
    """
    payload = [entry.to_dict() for entry in _ordered(entries)]
    path.parent.mkdir(parents=True, exist_ok=True)
    _ = path.write_text(json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="UTF-8", newline="\n")
    return path


def merge(
    entries: Sequence[VersionIndex],
    version: Version,
    severity: Severity,
    manifests: Mapping[Source, ManifestDigest] | None = None,
) -> list[VersionIndex]:
    """合并本次版本，相同版本的 severity / manifests 被替换，其余条目原样保留"""
    existing = find(entries, version)
    merged_manifests = manifests if manifests is not None else (existing.manifests if existing else {})
    key = str(version)
    merged = [entry for entry in entries if str(entry.version) != key]
    merged.append(VersionIndex(version=version, severity=severity, manifests=merged_manifests))
    return _ordered(merged)


def assert_preserved(before: Sequence[VersionIndex], after: Sequence[VersionIndex], version: Version) -> None:
    """除本次版本外，每个条目的 manifests 必须逐项不变"""
    key = str(version)
    after_map = {str(entry.version): entry for entry in after}
    for entry in before:
        if str(entry.version) == key:
            continue
        current = after_map.get(str(entry.version))
        if current is None:
            raise VersionIndexError(f"版本索引写入后丢失条目 {entry.version}")
        if dict(current.manifests) != dict(entry.manifests):
            raise VersionIndexError(f"版本索引写入后 {entry.version} 的清单摘要被改动，疑似解析/序列化丢字段")


def find(entries: Sequence[VersionIndex], version: Version) -> VersionIndex | None:
    """查找指定版本，若不存在返回 None"""
    key = str(version)
    return next((entry for entry in entries if str(entry.version) == key), None)


@dataclass(frozen=True, slots=True)
class Reconciled:
    """线上索引与本地索引对齐的结果

    :param entries: 合并后的条目（版本倒序）
    :param added: 线上有、本地没有的版本
    :param changed: 两边都有但内容不同的版本
    :param kept: 本地独有、线上索引里没有的版本，原样保留
    """

    entries: list[VersionIndex]
    added: list[Version]
    changed: list[Version]
    kept: list[Version]


def reconcile(online: Sequence[VersionIndex], local: Sequence[VersionIndex]) -> Reconciled:
    """以线上为准对齐本地索引

    线上有的版本，manifests 与 severity 一律取线上；线上没有、本地有的版本原样保留——
    待发布版本的 severity 占位是仓库唯一独占的信息，整份覆盖会让 `bump` 的闸门失效。
    """
    local_map = {str(entry.version): entry for entry in local}
    online_keys = {str(entry.version) for entry in online}

    added = [entry.version for entry in online if str(entry.version) not in local_map]
    changed = [
        entry.version
        for entry in online
        if (before := local_map.get(str(entry.version))) is not None and before.to_dict() != entry.to_dict()
    ]
    kept = [entry.version for entry in local if str(entry.version) not in online_keys]
    merged = _ordered([*online, *(entry for entry in local if str(entry.version) not in online_keys)])
    return Reconciled(entries=merged, added=added, changed=changed, kept=kept)
