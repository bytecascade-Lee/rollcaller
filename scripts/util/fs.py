import re
from functools import lru_cache
from pathlib import Path

from common.constant.paths import PROJECT_BASE_DIR

# Windows 文件名非法字符：< > : " / \ | ? * 以及 ASCII 控制字符 0x00-0x1F
# 额外把空白字符也一并替换，保持生成的文件名整洁
# （Windows 本身允许文件名中间含空格，此处仅为可读性考虑）
_WIN_ILLEGAL_CHARS = re.compile(r'[<>:"/\\|?*\x00-\x1f\s]+')

# Windows 保留设备名（不区分大小写，且带扩展名同样被保留，如 CON.txt）
_WIN_RESERVED_NAMES = frozenset(
    ["CON", "PRN", "AUX", "NUL"] + [f"COM{i}" for i in range(1, 10)] + [f"LPT{i}" for i in range(1, 10)]
)


def sanitize_filename(name: str, default: str = "unnamed") -> str:
    """
    将任意字符串清洗为可安全用作 Windows 文件名的形式

    处理内容：
        1. 非法字符 < > : " / \\ | ? * 及 ASCII 控制字符 -> 下划线，连续合并
        2. 空白字符 空格、Tab 等 -> 下划线
        3. 首尾的空格与点
        4. Windows 保留设备名 CON/PRN/AUX/NUL/COM1-9/LPT1-9 -> 前缀下划线
        5. 清洗后为空则返回 default

    未处理情况：
        1. 路径长度限制（MAX_PATH）
        2. Unicode 规范化
        3. 扩展名保留

    :param name: 待处理的文件名字
    :param default: 处理后名字若为空则返回的默认值
    """
    if not isinstance(name, str):
        name = str(name)

    cleaned = name.strip(" .")
    cleaned = _WIN_ILLEGAL_CHARS.sub("_", cleaned)

    if not cleaned:
        return default

    stem = cleaned.split(".", 1)[0].upper()
    if stem in _WIN_RESERVED_NAMES:
        cleaned = f"_{cleaned}"

    return cleaned


@lru_cache(maxsize=128)
def relative_path(pathname: Path, relative_to: Path = PROJECT_BASE_DIR) -> str:
    """把路径转成相对 `relative_to`（默认项目根）的 POSIX 路径；不在其下时原样返回"""
    try:
        return Path(pathname).resolve().relative_to(relative_to).as_posix()
    except ValueError, OSError:
        return str(pathname)


def write_if_changed(path: Path, content: str) -> bool:
    """
    当文件内容变化时，写入

    :param path: 目标文件，父目录不存在时自动创建
    :param content: 完整文件内容，按照 UTF-8 编解码，以 LF 格式换行写入

    :return: True 表示已写入；False 内容相同，没有写入
    """
    data = content.encode("utf-8")
    if path.is_file() and path.read_bytes() == data:
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    _ = path.write_bytes(data)
    return True
