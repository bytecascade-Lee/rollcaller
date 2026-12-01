#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
两个生态的依赖 → `Component` 列表
"""

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from cli import cargo, pnpm
from common import support
from common.constant.paths import PROJECT_BASE_DIR
from common.enums.action import Action

from .errors import NoticesError
from .rules import LICENSE_OVERRIDES
from .scan import copyright_of
from .spdx import license_ids


@dataclass(frozen=True, slots=True)
class Component:
    """一个随安装包分发的第三方组件"""

    name: str
    version: str
    licenses: tuple[str, ...]
    copyright: str
    root: Path | None


def _is_local(manifest_path: str) -> bool:
    """工作区自身的 crate 不算第三方"""
    try:
        return Path(manifest_path).is_relative_to(PROJECT_BASE_DIR)
    except OSError, ValueError:
        return False


def _undeclared_error(name: str) -> NoticesError:
    return NoticesError(
        f"对于组件 {name!r}，无法判定有效的的许可证；请在确认其真实许可后，"
        f"写进 scripts/codegen/licenses/rules.py 的 LICENSE_OVERRIDES，再重新生成"
    )


def load_rust() -> list[Component]:
    """按发布目标收集静态链接进可执行文件的 crate"""
    packages: dict[tuple[str, str], dict[str, Any]] = {}
    for supported in support.entries(Action.RELEASE):
        metadata = json.loads(cargo.licenses(supported.target))
        for package in metadata["packages"]:
            if _is_local(str(package["manifest_path"])):
                continue
            packages[(str(package["name"]), str(package["version"]))] = package

    components: list[Component] = []
    for (name, version), package in sorted(packages.items()):
        ids = license_ids(str(package.get("license") or ""))
        if not ids:
            raise _undeclared_error(name)
        root = Path(str(package["manifest_path"])).parent
        authors = ", ".join(str(author) for author in package.get("authors") or [])
        components.append(
            Component(
                name=name,
                version=version,
                licenses=ids,
                copyright=copyright_of(root, authors or "（未声明）"),
                root=root,
            )
        )
    return components


def load_node() -> list[Component]:
    """收集打包进前端资源的生产依赖"""
    buckets: dict[str, Any] = json.loads(pnpm.licenses())

    components: list[Component] = []
    for bucket, entries in buckets.items():
        for entry in entries:
            name = str(entry["name"])
            declaration = str(entry.get("license") or bucket)
            ids = license_ids(declaration)
            if not ids:
                override = LICENSE_OVERRIDES.get(name)
                if override is None:
                    raise _undeclared_error(name)
                ids = license_ids(override)
            paths = [Path(str(path)) for path in entry.get("paths") or []]
            root = next((path for path in paths if path.is_dir()), None)
            author = entry.get("author")
            fallback = author if isinstance(author, str) and author.strip() else "（未声明）"
            for version in entry.get("versions") or ["—"]:
                components.append(
                    Component(
                        name=name,
                        version=str(version),
                        licenses=ids,
                        copyright=copyright_of(root, fallback),
                        root=root,
                    )
                )
    return components
