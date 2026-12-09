#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
产物记录写出
"""

import json
from collections.abc import Sequence
from pathlib import Path

from common.entity.asset import AssetRecord, AssetRecordError
from common.entity.target import Target
from common.entity.version import Version
from common.enums.kind import Kind


class ArtifactManifestError(Exception):
    """产物记录无法生成或写出"""


def encode(records: Sequence[AssetRecord]) -> str:
    """把记录序列化为 jsonl：一行一条、UTF-8、LF 行尾"""
    if not records:
        raise ArtifactManifestError("没有任何产物记录可写出")
    return "".join(json.dumps(record.to_dict(), ensure_ascii=False) + "\n" for record in records)


def write(version: Version, target: Target, produced: Sequence[tuple[Kind, Path]], directory: Path) -> Path:
    """按产物列表写出该目标的记录文件，返回记录路径"""
    if not produced:
        raise ArtifactManifestError(f"目标 {target.triple!r} 没有产出任何载荷，无法写出产物记录")

    try:
        records = [
            AssetRecord(version=version, target=target, kind=kind, file_name=path.name) for kind, path in produced
        ]
    except AssetRecordError as e:
        raise ArtifactManifestError(f"目标 {target.triple!r} 的产物记录不合法: {e}") from e

    directory.mkdir(parents=True, exist_ok=True)
    path = directory / AssetRecord.name(target)
    _ = path.write_text(encode(records), encoding="UTF-8", newline="\n")
    return path
