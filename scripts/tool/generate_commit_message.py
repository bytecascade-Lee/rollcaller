#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
生成提交日志（Change Log）脚本

按 Git 标签 / commit 范围导出 Markdown，默认取「最新标签..HEAD」，仓库没有任何标签时从根提交开始。

分组策略：
    - 主线上（--first-parent）的每个 merge commit 作为二级标题
    - 该 merge 引入的分支提交（`M^1..M`）作为其下的三级标题
    - 未归属任何 merge 的提交汇总到「直接提交」二级标题

用法:
    uv run ./scripts/tool/generate_commit_message.py                      # 最新标签..HEAD，无标签则 --root
    uv run ./scripts/tool/generate_commit_message.py -a                   # --root..HEAD（所有提交）
    uv run ./scripts/tool/generate_commit_message.py -s v0.1.0            # v0.1.0..HEAD（不含 v0.1.0）
    uv run ./scripts/tool/generate_commit_message.py -e v0.2.0            # --root..v0.2.0（含 v0.2.0）
    uv run ./scripts/tool/generate_commit_message.py -s v0.1.0 -e v0.2.0  # v0.1.0..v0.2.0（不含起点，含终点）
"""

import argparse
import re
import sys
from collections.abc import Sequence
from dataclasses import dataclass, field
from datetime import datetime
from pathlib import Path

from cli import git
from common.constant.paths import DOCS_DIR
from common.logger import error, info, success
from util import fs

OUT_DIR = DOCS_DIR / "changes"

# `Merge branch 'xxx'` / `Merge branch "xxx" into yyy`
_MERGE_BRANCH_PATTERN = re.compile(r"Merge branch ['\"]([^'\"]+)['\"]")


class ChangelogError(Exception):
    """仓库状态或范围参数不满足生成条件"""


@dataclass(frozen=True, slots=True)
class Commit:
    """一条 git log 记录：只承载值，渲染版式归本工具"""

    commit_hash: str
    subject: str = ""
    body: str = ""
    abbreviated_hash: str = field(init=False)

    def __post_init__(self) -> None:
        if not self.commit_hash:
            raise ValueError("commit_hash 不能为空")
        object.__setattr__(self, "abbreviated_hash", self.commit_hash[git.ABBREVIATED_HASH_SLICE])


# 分组结果的元素：(merge 提交, 该 merge 引入的提交列表)
MergeGroup = tuple[Commit, list[Commit]]


def _parse_args(argv: Sequence[str] | None = None) -> argparse.Namespace:
    """解析命令行参数"""
    parser = argparse.ArgumentParser(
        description="生成 git 变更日志 (Change Log)",
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog="""
示例:
  %(prog)s                         # 最新标签..HEAD（无标签时 --root）
  %(prog)s -a                      # --root..HEAD (所有提交)
  %(prog)s -s v0.1.0               # v0.1.0..HEAD (不包含 v0.1.0)
  %(prog)s -e v0.2.0               # --root..v0.2.0 (包含 v0.2.0)
  %(prog)s -s v0.1.0 -e v0.2.0     # v0.1.0..v0.2.0 (不包含 v0.1.0, 包含 v0.2.0)
        """,
    )
    _ = parser.add_argument("-a", "--all", action="store_true", help="生成所有提交，忽略 -s/-e")
    _ = parser.add_argument("-s", "--start", help="起始 tag/commit (不包含)")
    _ = parser.add_argument("-e", "--end", help="结束 tag/commit (包含)")
    return parser.parse_args(argv)


def _require_ref(ref: str, flag: str) -> str:
    """校验标签 / commit 是否存在，返回原值"""
    if not git.try_rev_parse(ref):
        raise ChangelogError(f"无法解析 {flag} 的 {ref!r}，请确认标签或 commit hash 是否存在")
    return ref


def _resolve_range(start: str | None, end: str | None, *, all_commits: bool) -> tuple[str, str]:
    """
    把 -a / -s / -e 归一成 (start, end)，start 不含、end 含：

    | 场景 | `--all` | `--start` | `--end` | 仓库标签 | 最终 start | 最终 end | 说明 |
    | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
    | 1 | 开启 | 任意（忽略） | 任意（忽略） | 任意 | `root` | `HEAD` | 最高优先级，直接覆盖 |
    | 2 | 关闭 | 提供 | 提供 | 任意 | 原值 | 原值 | 两侧都显式给出，只做存在性校验 |
    | 3 | 关闭 | 提供 | 未传 | 任意 | 原值 | `HEAD` | 只有起点，终点补 `HEAD` |
    | 4 | 关闭 | 未传 | 提供 | 任意 | `root` | 原值 | 只有终点，起点补初始提交 |
    | 5 | 关闭 | 未传 | 未传 | 至少一个标签 | `最新标签` | `HEAD` | 按创建时间取最新标签 |
    | 6 | 关闭 | 未传 | 未传 | 无标签 | `root` | `HEAD` | 降级为全量 |
    """
    if all_commits:
        return "root", "HEAD"

    if start is not None:
        _require_ref(start, "--start")
    if end is not None:
        _require_ref(end, "--end")

    if start is None and end is None:
        latest = git.latest_tag()
        return (latest, "HEAD") if latest else ("root", "HEAD")

    return start or "root", end or "HEAD"


def _range_spec(start: str, end: str) -> str:
    """把归一后的 (start, end) 转换成 `git log` / `git rev-list` 的 range 参数"""
    if start != "root":
        return f"{start}..{end}"
    if end == "HEAD":
        return "--root"
    return end


def _log_commits(start: str, end: str) -> list[Commit]:
    """读取 (start, end] 区间内的所有提交，按时间升序"""
    # %H=完整 hash  %s=标题  %b=正文
    # \x00 分隔字段，\x01 分隔提交
    output = git.log_commits(_range_spec(start, end))
    if not output:
        return []

    commits: list[Commit] = []
    for block in output.rstrip("\x01").split("\x01"):
        if not block:
            continue
        parts = block.split("\x00")
        if len(parts) < 3:
            continue
        commit_hash, subject, body = parts[:3]
        commits.append(
            Commit(
                commit_hash=commit_hash.strip(),
                subject=subject,
                body=body,
            )
        )
    return commits


def _list_mainline_merges(start: str, end: str) -> list[str]:
    """按第一父链列出区间内的 merge commit hash（时间升序）"""
    return git.log_mainline_merges(_range_spec(start, end))


def _list_branch_hashes(merge_hash: str) -> set[str]:
    """列出 `merge_hash^1..merge_hash` 的提交 hash（含 merge 自身，调用方负责排除）"""
    return set(git.rev_list(f"{merge_hash}^1..{merge_hash}"))


def _branch_name(subject: str) -> str:
    """从 merge 提交的标题里提取分支名；匹配不到时回退到整个标题"""
    match = _MERGE_BRANCH_PATTERN.search(subject)
    return match.group(1) if match else subject


def _group_commits(commits: Sequence[Commit], start: str, end: str) -> tuple[list[MergeGroup], list[Commit]]:
    """
    按主线 merge 分组，返回 (merge 组列表, 未归属的提交列表)。

    - 主线上每个 merge commit 是一个二级标题
    - `M^1..M` 与区间内提交的交集作为该组的三级标题
    - 同一提交被多个 merge 认领时，按 merge 出现顺序先到先得
    - 剩余未被认领的提交（含游离的子 merge）归入「直接提交」
    """
    by_hash = {c.commit_hash: c for c in commits}
    merge_hashes = _list_mainline_merges(start, end)

    claimed: set[str] = set(merge_hashes)
    groups: list[MergeGroup] = []

    for merge_hash in merge_hashes:
        merge_commit = by_hash.get(merge_hash)
        if merge_commit is None:
            continue
        branch_hashes = _list_branch_hashes(merge_hash) - claimed
        members = [c for c in commits if c.commit_hash in branch_hashes]
        claimed.update(m.commit_hash for m in members)
        groups.append((merge_commit, members))

    direct = [c for c in commits if c.commit_hash not in claimed]
    return groups, direct


def _render_commit(commit: Commit, index: int) -> str:
    """把单个提交渲染为三级标题条目"""
    parts = [
        f"### {index}. {commit.subject}\t`{commit.abbreviated_hash}`\n\n",
    ]
    body = commit.body.strip()
    if body:
        parts.append(f"{body}\n")
    return "".join(parts)


def _render_markdown(
    groups: Sequence[MergeGroup],
    direct: Sequence[Commit],
    start: str,
    end: str,
    total: int,
) -> str:
    """生成 Markdown 内容"""
    generated_at = datetime.now().astimezone().strftime("%Y-%m-%d %H:%M:%S %Z")
    out: list[str] = [
        "# 提交日志\n",
        f"\n**生成时间**: {generated_at}  \n",
        f"**当前分支**: {git.current_branch()}  \n",
        f"**版本范围**: {start} → {end}  \n",
        f"**提交总数**: {total}\n",
        "\n---\n",
    ]

    if total == 0:
        out.append("\n## 无提交\n")
        out.append(f"\n在范围 `{start} -> {end}` 内没有新的变更。\n")
        return "".join(out)

    for merge_index, (merge_commit, members) in enumerate(groups, start=1):
        out.append(f"\n## {merge_index}. {_branch_name(merge_commit.subject)}\t`{merge_commit.abbreviated_hash}`\n")
        body = merge_commit.body.strip()
        if body:
            out.append(f"\n{body}\n")
        if members:
            for commit_index, member in enumerate(members, start=1):
                out.append("\n")
                out.append(_render_commit(member, commit_index))
        else:
            out.append("\n_该合并未引入范围内的其他提交_\n")
        out.append("\n---\n")

    if direct:
        out.append("\n## 直接提交\n")
        for index, commit in enumerate(direct, start=1):
            out.append("\n")
            out.append(_render_commit(commit, index))

    return "".join(out)


def _save(content: str, start: str, end: str) -> Path:
    """保存 Change Log 到文件"""
    filename = f"{fs.sanitize_filename(start)}-to-{fs.sanitize_filename(end)}.md"
    path = OUT_DIR / filename
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    return path


def main(argv: Sequence[str] | None = None) -> int:
    args = _parse_args(argv)
    if not git.is_repo():
        raise ChangelogError("当前目录不在 Git 仓库")

    start, end = _resolve_range(args.start, args.end, all_commits=args.all)
    info(f"生成的范围是：{start} 至 {end}")

    commits = _log_commits(start, end)
    info(f"在该范围内共找到 {len(commits)} 个提交")

    groups, direct = _group_commits(commits, start, end)
    info(f"识别到 {len(groups)} 个主线合并，{len(direct)} 个直接提交")

    info("准备生成 Markdown 内容...")
    content = _render_markdown(groups, direct, start, end, len(commits))
    info(f"已生成 {len(content)} 个字符的 Markdown")

    path = _save(content, start, end)
    success(f"Markdown 内容已保存到: {path}，大小为 {path.stat().st_size / 1024:.3f} KB")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (git.GitError, ChangelogError) as e:
        error(f"生成提交日志失败: {e}")
        sys.exit(1)
