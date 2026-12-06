#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
产物加载
"""

import json
from collections.abc import Sequence
from pathlib import Path

from common import support
from common.entity.asset import RECORD_PREFIX, RECORD_SUFFIX, Asset, AssetRecord, AssetRecordError
from common.entity.version import Version
from common.enums.action import Action
from common.enums.arch import Arch
from common.enums.kind import Kind
from common.enums.mode import Mode
from common.enums.os import OS
from util.str_format import join_repr

# 清单 / 签名 / 哈希 / 说明文件不是「产物」，不参与未知文件检查
_IGNORED_SUFFIXES = frozenset({".sig", ".sha256", ".json", ".md"})

# 排序一律按枚举声明顺序，避免 arm64 因字典序被排到 x86_64 前面
_OS_ORDER = {os: index for index, os in enumerate(OS)}
_ARCH_ORDER = {arch: index for index, arch in enumerate(Arch)}
_KIND_ORDER = {kind: index for index, kind in enumerate(Kind)}


class AssetManifestError(Exception):
    """产物记录缺失、不合法，或与目录内容 / 支持表对不上"""


def _expected(mode: Mode) -> dict[str, frozenset[Kind]]:
    """该模式必须产出的载荷：目标三元组 -> 载荷集合"""
    match mode:
        case Mode.CI:
            entries = support.pipeline_entries()
            kinds = support.RELEASE_KINDS
        case Mode.LOCAL:
            entries = support.entries(Action.BUILD)
            kinds = support.LOCAL_KINDS
    if not entries:
        raise AssetManifestError(f"支持表中没有开放 {mode.value!r} 所需动作档位的目标")

    declared: dict[str, frozenset[Kind]] = {}
    for entry in entries:
        payloads = entry.kinds & kinds
        if not payloads:
            raise AssetManifestError(f"目标 {entry.target.triple!r} 没有任何可用于 {mode.value!r} 的载荷")
        declared[entry.target.triple] = payloads
    return declared


def _read(path: Path, version: Version) -> list[AssetRecord]:
    """读一份记录文件，逐行校验"""
    records: list[AssetRecord] = []
    for number, line in enumerate(path.read_text(encoding="UTF-8").splitlines(), start=1):
        if not line.strip():
            continue
        label = f"{path.name} 第 {number} 行"
        try:
            raw = json.loads(line)
        except json.JSONDecodeError as e:
            raise AssetManifestError(f"{label}: 不是合法的 JSON: {e}") from e
        try:
            record = AssetRecord.from_dict(raw, label)
        except AssetRecordError as e:
            raise AssetManifestError(str(e)) from e
        if record.version != version:
            raise AssetManifestError(f"{label}: 记录里的版本是 {record.version}，本次发布的却是 {version}")
        records.append(record)

    if not records:
        raise AssetManifestError(f"{path.name}: 产物记录为空")
    return records


def _group(record_paths: Sequence[Path], version: Version) -> dict[str, list[AssetRecord]]:
    """把全部记录按目标三元组归并，同一载荷重复出现直接报错"""
    by_target: dict[str, list[AssetRecord]] = {}
    seen: dict[str, set[Kind]] = {}
    for path in record_paths:
        for record in _read(path, version):
            triple = record.target.triple
            kinds = seen.setdefault(triple, set())
            if record.kind in kinds:
                raise AssetManifestError(f"{path.name}: 目标 {triple!r} 的载荷 {record.kind.key!r} 出现了不止一次")
            kinds.add(record.kind)
            by_target.setdefault(triple, []).append(record)
    return by_target


def _check_coverage(by_target: dict[str, list[AssetRecord]], expected: dict[str, frozenset[Kind]], mode: Mode) -> None:
    """记录与支持表双向核对：缺的、多的、以及未注册的目标一次全报出来"""
    actual = {triple: frozenset(record.kind for record in records) for triple, records in by_target.items()}
    problems: list[str] = []

    missing = [triple for triple in expected if triple not in actual]
    if missing:
        problems.append(f"缺少这些目标的产物记录: {join_repr(missing)}")

    for triple in actual:
        if triple not in expected:
            problems.append(f"目标 {triple!r} 未在支持表中开放 {mode.value!r} 档位，不该出现在记录里")

    for triple, kinds in expected.items():
        if triple not in actual:
            continue
        absent = kinds - actual[triple]
        if absent:
            problems.append(f"目标 {triple!r} 缺少载荷: {join_repr(sorted(kind.key for kind in absent))}")
        surplus = actual[triple] - kinds
        if surplus:
            problems.append(f"目标 {triple!r} 多出载荷: {join_repr(sorted(kind.key for kind in surplus))}")

    if problems:
        detail = "\n".join(f"- {problem}" for problem in problems)
        raise AssetManifestError(f"产物记录与支持表对不上（{mode.value!r}）:\n{detail}")


def _require_no_stray(directory: Path, declared: set[str], record_paths: Sequence[Path]) -> None:
    """目录里只允许出现记录声明的产物、它们的伴生文件、记录本身，以及清单 / 说明这类 .json / .md"""
    allowed = declared | {path.name for path in record_paths}
    stray = []
    for path in directory.iterdir():
        if not path.is_file() or path.name.startswith("."):
            continue
        if path.suffix.lower() in _IGNORED_SUFFIXES or path.name in allowed:
            continue
        stray.append(path.name)
    if stray:
        raise AssetManifestError(
            f"{str(directory)!r} 中存在产物记录未声明的文件: {sorted(stray)!r}；请清理与本次发布无关的文件"
        )


def load(directory: Path, version: Version, mode: Mode) -> list[Asset]:
    """读记录 -> 覆盖核对 -> 定位文件 -> 未知文件检查，返回按 OS / Arch / Kind 声明顺序排好的产物"""
    if not directory.is_dir():
        raise AssetManifestError(f"产物目录不存在: {str(directory)!r}")

    record_paths = sorted(directory.glob(f"{RECORD_PREFIX}*{RECORD_SUFFIX}"))
    if not record_paths:
        raise AssetManifestError(
            f"在 {str(directory)!r} 中未找到任何产物记录 {RECORD_PREFIX}*{RECORD_SUFFIX}；"
            "构建脚本应写出该文件并随产物一起上传"
        )
    if mode == Mode.LOCAL and len(record_paths) > 1:
        raise AssetManifestError(
            f"本地发布目录应只包含一个目标的产物记录，实际有 {len(record_paths)} 份: "
            f"{join_repr(path.name for path in record_paths)}"
        )

    by_target = _group(record_paths, version)
    expected = _expected(mode)
    if mode == Mode.LOCAL:
        # 本地只允许一个目标，把期望收窄到它，再走同一套覆盖核对
        triple = next(iter(by_target))
        if triple not in expected:
            raise AssetManifestError(f"目标 {triple!r} 未在支持表中开放 {Action.BUILD.value!r} 档位")
        expected = {triple: expected[triple]}
    _check_coverage(by_target, expected, mode)

    assets: list[Asset] = []
    for records in by_target.values():
        for record in records:
            path = directory / record.file_name
            if not path.is_file():
                raise AssetManifestError(
                    f"{AssetRecord.name(record.target)} 声明了 {record.file_name!r}，"
                    f"但 {str(directory)!r} 里没有这个文件"
                )
            assets.append(Asset(target=record.target, kind=record.kind, path=path))

    _require_no_stray(directory, {asset.path.name for asset in assets}, record_paths)
    return sorted(
        assets,
        key=lambda asset: (_OS_ORDER[asset.target.os], _ARCH_ORDER[asset.target.arch], _KIND_ORDER[asset.kind]),
    )
