#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
依赖更新检查入口

顺序：
    后端 cargo -> 前端 pnpm -> 脚本 uv


标记说明：
    ✗ 拿不到最新版
    ↑ 有新版本且拿得到

用法:
    uv run ./scripts/outdated.py
    uv run ./scripts/outdated.py --check     # 存在 ✗ 项时以 1 退出
"""

import argparse
import json
import re
import sys
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from cli import cargo, pnpm, uv
from common.constant.paths import PACKAGE_JSON_PATH
from common.logger import error, info, success
from util.sigint import graceful_sigint, never_interrupted
from util.str_format import padding

# cargo 的预览行：`    Updating tauri v2.12.5 -> v2.12.7 (available: v2.13.0)`
_CARGO_CHANGE_RE = re.compile(
    r"""^\s+(?P<action>Adding|Downgrading|Updating)\s+(?P<name>\S+)\s+v(?P<before>[0-9][^\s()]*)
    (?:\s+->\s+v(?P<after>[0-9][^\s()]*))?
    (?:\s+\(available:\s+v(?P<available>[0-9][^\s()]*)\))?$""",
    re.VERBOSE | re.MULTILINE,
)
# uv 的树行：`├── ruff v0.17.5 (group: dev) (latest: v0.17.6)`
_UV_LINE_RE = re.compile(r"^[├└]── (?P<name>\S+) v(?P<current>[0-9][^\s]*)")
_UV_LATEST_RE = re.compile(r"\(latest: v(?P<latest>[^)]+)\)")
# package.json 里的版本要求
_RANGE_RE = re.compile(r"^(?P<op>[\^~=]?)(?P<version>[0-9]+(?:\.[0-9]+){0,2})$")

_NAME_WIDTH = 34
_VERSION_WIDTH = 10


class OutdatedError(Exception):
    """外部工具的输出不是预期结构"""


@dataclass(frozen=True, slots=True)
class Outdated:
    """
    一条「有更新版本」的记录

    :param name: 依赖名
    :param current: 当前锁定的版本
    :param latest: 上游最新版本
    :param note: 拿不到最新版的原因；空串表示拿得到
    """

    name: str
    current: str
    latest: str
    note: str = ""

    @property
    def blocked(self) -> bool:
        """最新版是否拿不到：超出声明约束，或被 links 这类解析冲突挡住"""
        return bool(self.note)


def _as_mapping(value: object, what: str) -> Mapping[str, object]:
    """把 JSON 里的一段收窄成对象，失败时报出是哪一段"""
    if not isinstance(value, Mapping):
        raise OutdatedError(f"{what} 不是对象: {value!r}")
    return cast("Mapping[str, object]", value)


def _as_sequence(value: object, what: str) -> Sequence[object]:
    """把 JSON 里的一段收窄成数组"""
    if not isinstance(value, Sequence) or isinstance(value, str):
        raise OutdatedError(f"{what} 不是数组: {value!r}")
    return value


def _text_of(item: Mapping[str, object], key: str) -> str:
    """取一个字符串字段，缺失或类型不对时给空串"""
    value = item.get(key)
    return value if isinstance(value, str) else ""


def _triple(text: str) -> tuple[int, int, int] | None:
    """把 `1`/`1.2`/`1.2.3` 补成三元组；带预发布或构建标记的返回 None（这类不判范围）"""
    parts = text.split(".")
    if not all(part.isdigit() for part in parts) or not 1 <= len(parts) <= 3:
        return None
    major, minor, patch, *_ = [*map(int, parts), 0, 0, 0]
    return major, minor, patch


def _satisfies(version: str, requirement: str) -> bool | None:
    """
    判断 version 是否落在 requirement 里

    :return: True/False 为判定结果；None 表示要求写法超出本函数的识别范围（如 `||`、`>=`），不下结论
    """
    spec = _RANGE_RE.match(requirement.strip())
    released = _triple(version)
    if spec is None or released is None:
        return None

    floor = _triple(spec["version"])
    if floor is None:
        return None
    if released < floor:
        return False

    major, minor, patch = floor
    match spec["op"]:
        case "=" | "":
            return released == floor
        case "~":
            return released < (major, minor + 1, 0)
        case _:  # caret：最高位非零的位置进一
            ceiling = (major + 1, 0, 0) if major else (0, minor + 1, 0) if minor else (0, 0, patch + 1)
            return released < ceiling


def _cargo_direct_names() -> set[str]:
    """cargo 元数据里根包声明过的依赖名（跳过 path 依赖）"""
    metadata = _as_mapping(cast("object", json.loads(cargo.direct_dependencies())), "cargo metadata")
    packages = _as_sequence(metadata.get("packages"), "packages")
    if not packages:
        raise OutdatedError("cargo metadata 里没有 packages")

    names: set[str] = set()
    for item in _as_sequence(_as_mapping(packages[0], "packages[0]").get("dependencies"), "dependencies"):
        dependency = _as_mapping(item, "dependencies[]")
        if dependency.get("source") is not None:
            names.add(_text_of(dependency, "name"))
    return names


def _cargo_rows() -> list[Outdated]:
    """从 `cargo update --dry-run` 的预览里挑出直接依赖的变动"""
    direct = _cargo_direct_names()

    rows: list[Outdated] = []
    for match in _CARGO_CHANGE_RE.finditer(cargo.update_preview()):
        if match["name"] not in direct:
            continue
        current = match["before"]
        after = match["after"]
        available = match["available"]
        if available is None:
            # Adding 没有 -> 后半段，此时 cargo 直接拿到 before，不算「有更新」
            if after is None or after == current:
                continue
            rows.append(Outdated(match["name"], current, after))
        else:
            # 同名可能共存多个 major（jiff 0.2 是直接依赖、1.0 是别人的传递依赖），
            # 只有「拿不到最新版」的那条值得报，其余镜像行被上面的 after == current 规则挡掉
            rows.append(Outdated(match["name"], current, available, f"cargo 只能到 {after or current}"))
    return rows


def _declared_ranges() -> dict[str, str]:
    """package.json 里声明过的版本要求，production 与 development 合并"""
    manifest = _as_mapping(
        cast("object", json.loads(Path(PACKAGE_JSON_PATH).read_text(encoding="UTF-8"))), "package.json"
    )

    ranges: dict[str, str] = {}
    for section in ("dependencies", "devDependencies"):
        declared = manifest.get(section)
        if isinstance(declared, Mapping):
            for name, requirement in cast("Mapping[str, object]", declared).items():
                if isinstance(requirement, str):
                    ranges[name] = requirement
    return ranges


def _pnpm_rows() -> list[Outdated]:
    """把 `pnpm outdated --format json` 折成统一的记录，范围判定用 package.json 的声明自己算"""
    payload = pnpm.outdated()
    if not payload:
        return []

    ranges = _declared_ranges()
    rows: list[Outdated] = []
    for name, item in _as_mapping(cast("object", json.loads(payload)), "pnpm outdated").items():
        entry = _as_mapping(item, f"pnpm outdated.{name}")
        current, latest = _text_of(entry, "current"), _text_of(entry, "latest")
        if not current or not latest:
            continue
        # wanted 字段在当前 pnpm 版本里恒等于 current，不能用来判断「是否超出声明范围」
        requirement = ranges.get(name)
        allowed = _satisfies(latest, requirement) if requirement is not None else None
        rows.append(Outdated(name, current, latest, "不在 package.json 声明范围内" if allowed is False else ""))
    return rows


def _uv_rows() -> list[Outdated]:
    """解析 `uv tree --outdated --depth 1`：只有确实有新版的行才带 `(latest: …)`"""
    rows: list[Outdated] = []
    for line in uv.outdated().splitlines():
        head = _UV_LINE_RE.match(line)
        latest = _UV_LATEST_RE.search(line)
        if head is None or latest is None:
            continue
        rows.append(Outdated(head["name"], head["current"], latest["latest"]))
    return rows


def _print_row(row: Outdated) -> None:
    """打印一行；拿不到的项排在前面，并把原因一并写出来"""
    mark = "✗" if row.blocked else "↑"
    line = f"    {mark} {padding(row.name, _NAME_WIDTH)} {padding(row.current, _VERSION_WIDTH)} -> {row.latest}"
    if row.blocked:
        line += f"（{row.note}）"
    print(line)


def _report(label: str, rows: list[Outdated]) -> None:
    """打印一个生态的结果：拿不到的在前，可直接升的在后"""
    if not rows:
        success(f"{label}：没有更新的版本")
        return

    blocked = [row for row in rows if row.blocked]
    summary = f"{label}：{len(rows)} 项有更新"
    if blocked:
        summary += f"，其中 {len(blocked)} 项拿不到最新版"
    info(summary)

    for row in [*blocked, *(row for row in rows if not row.blocked)]:
        _print_row(row)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="依赖更新检查入口：后端 cargo / 前端 pnpm / 脚本 uv 的直接依赖")

    _ = parser.add_argument("--check", action="store_true", help="存在拿不到最新版的依赖时以 1 退出")

    return parser.parse_args()


def main(*, is_interrupted: Callable[[], bool] = never_interrupted) -> int:
    args = parse_args()

    info("检查后端依赖")
    cargo_rows = _cargo_rows()
    if is_interrupted():
        return 0
    _report("后端", cargo_rows)

    info("检查前端赖")
    pnpm_rows = _pnpm_rows()
    if is_interrupted():
        return 0
    _report("前端", pnpm_rows)

    info("检查脚本依赖")
    uv_rows = _uv_rows()
    if is_interrupted():
        return 0
    _report("脚本", uv_rows)

    blocked = [row for row in (*cargo_rows, *pnpm_rows, *uv_rows) if row.blocked]
    if blocked:
        info(f"共 {len(blocked)} 项无法拿到最新版：{', '.join(row.name for row in blocked)}")
    else:
        success("所有直接依赖都拿得到最新版")

    return 1 if cast("bool", args.check) and blocked else 0


if __name__ == "__main__":
    with graceful_sigint() as is_interrupted:
        try:
            sys.exit(main(is_interrupted=is_interrupted))
        except (cargo.CargoError, pnpm.PnpmError, uv.UvError, OutdatedError, json.JSONDecodeError) as e:
            if not is_interrupted():
                error(f"检查失败: {e}")
                sys.exit(1)
