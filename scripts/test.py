#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
测试入口

顺序执行：
    刷新生成物 -> 后端测试 -> 前端测试

用法:
    uv run ./scripts/test.py -t x86_64-pc-windows-msvc -m local
    uv run ./scripts/test.py --target x86_64-pc-windows-msvc --mode ci
"""

import argparse
import json
import sys
import time
from collections.abc import Callable
from datetime import UTC, datetime

from cli import cargo, git, pnpm, rustc
from codegen import (
    CodegenError,
    GeneratedNotCommittedError,
    ensure_committed,
    generate_all,
)
from common import gate
from common.constant.paths import (
    DEVELOP_DATA_DIR,
    FRONTEND_ROUTING_ENTRIES_PATHS,
    THIRD_PARTY_NOTICES_PATH,
    TS_RS_PATHS,
)
from common.entity.target import Target, UnsupportedTargetError
from common.enums.action import Action
from common.enums.mode import Mode
from common.logger import error, info, success, warning
from util.sigint import graceful_sigint, never_interrupted
from util.time import format_to_iso_8601

# 后端测试的数据根
TESTS_DIR = DEVELOP_DATA_DIR / "tests"
TESTS_INDEX_PATH = TESTS_DIR / "tests.jsonl"


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="测试入口：刷新生成物后依次执行后端与前端测试")

    _ = parser.add_argument("-t", "--target", required=True, metavar="TRIPLE", help="完整 Rust 目标三元组")
    _ = parser.add_argument("-m", "--mode", choices=Mode.values(), help="测试记录的模式标注")

    return parser.parse_args()


def test_dirs() -> set[str]:
    """`data/tests` 下现存的测试数据目录名"""
    if not TESTS_DIR.is_dir():
        return set()
    return {entry.name for entry in TESTS_DIR.iterdir() if entry.is_dir()}


def record_test_round(
    *,
    target: Target,
    mode: Mode,
    started_at: str,
    started: float,
    known: set[str],
    exit_code: int | None,
) -> None:
    """
    向后端测试的记录文件追加一行

    :param target: 本次测试的目标三元组
    :param mode: 模式标注，只写进记录
    :param started_at: 开始时刻，规范 ISO 8601
    :param started: 开始时刻的 `time.monotonic()`，用于算耗时
    :param known: 开跑前已存在的目录，用于取差集
    :param exit_code: cargo 的退出码；超时或未启动时为 None
    """
    record = {
        "target": target.triple,
        "mode": mode.value,
        "started_at": started_at,
        "finished_at": format_to_iso_8601(datetime.now(UTC)),
        "duration": round(time.monotonic() - started, 3),
        "exit_code": exit_code,
        "dir_names": sorted(test_dirs() - known),
    }
    record_json = json.dumps(record, ensure_ascii=False, separators=(",", ":"))

    info(f"生成后端测试记录元数据：{record_json}")

    try:
        _ = TESTS_DIR.mkdir(parents=True, exist_ok=True)
        with TESTS_INDEX_PATH.open("a", encoding="utf-8", newline="\n") as handle:
            _ = handle.write(f"{record_json}\n")
    except OSError as failure:
        warning(f"写入测试记录失败，已忽略: {TESTS_INDEX_PATH!r}，错误信息为：{failure}")


def main(*, is_interrupted: Callable[[], bool] = never_interrupted) -> int:
    args = parse_args()

    mode = Mode(args.mode)
    target = Target(rustc.resolve_triple(args.target))

    _ = gate.ensure(target, Action.TEST, host=rustc.host_target())

    info(f"目标三元组: {target.triple!r} | 模式: {mode.value!r}")

    generate_all()

    # 中断若发生在代码生成期间，生成物已落盘，没必要再跑测试
    if is_interrupted():
        return 0

    ensure_committed(FRONTEND_ROUTING_ENTRIES_PATHS, label="代码生成的入口表")
    ensure_committed((THIRD_PARTY_NOTICES_PATH,), label="第三方许可证清单，依赖变动后需要重新生成")

    info(f"运行后端测试（{target.triple}）")
    # lib 测试会顺带执行 ts-rs 的导出测试，把类型写回 frontend/src/lib/types
    started_at = format_to_iso_8601(datetime.now(UTC))
    started = time.monotonic()
    known = test_dirs()
    exit_code: int | None = None
    try:
        exit_code = cargo.test(target)
    except cargo.CargoError as failure:
        # 退出码不在返回值里，在被 from 串起来的 ProcessError 上
        exit_code = getattr(failure.__cause__, "returncode", None)
        raise
    finally:
        record_test_round(
            target=target, mode=mode, started_at=started_at, started=started, known=known, exit_code=exit_code
        )

    if is_interrupted():
        return 0

    ensure_committed((TS_RS_PATHS,), label="ts-rs 导出的类型")

    info("运行前端测试")
    pnpm.test()

    success("前后端测试通过")
    return 0


if __name__ == "__main__":
    with graceful_sigint() as is_interrupted:
        try:
            sys.exit(main(is_interrupted=is_interrupted))
        except (
            CodegenError,
            GeneratedNotCommittedError,
            gate.GateError,
            git.GitError,
            pnpm.PnpmError,
            rustc.RustcError,
            cargo.CargoError,
            UnsupportedTargetError,
        ) as e:
            if not is_interrupted():
                error(f"测试失败: {e}")
                sys.exit(1)
