from enum import StrEnum
from typing import override


class Severity(StrEnum):
    NORMAL = "normal"
    IMPORTANT = "important"
    CRITICAL = "critical"

    @classmethod
    def default(cls) -> "Severity":
        return Severity.NORMAL

    @classmethod
    def values(cls) -> tuple[str, ...]:
        return tuple(severity.value for severity in cls)

    @property
    def label(self) -> str:
        """面向用户的更新级别，发布页正文里不出现 normal / important 这类内部词"""
        match self:
            case Severity.NORMAL:
                return "普通更新"
            case Severity.IMPORTANT:
                return "重要更新"
            case Severity.CRITICAL:
                return "紧急更新"
            case _ as unreachable:
                raise AssertionError(unreachable)

    @property
    def _rank(self) -> int:
        match self:
            case Severity.NORMAL:
                return 0
            case Severity.IMPORTANT:
                return 1
            case Severity.CRITICAL:
                return 2
            case _ as unreachable:
                raise AssertionError(unreachable)

    @override
    def __lt__(self, other):
        if isinstance(other, Severity):
            return self._rank < other._rank
        return NotImplemented

    @override
    def __le__(self, other):
        if isinstance(other, Severity):
            return self._rank <= other._rank
        return NotImplemented

    @override
    def __gt__(self, other):
        if isinstance(other, Severity):
            return self._rank > other._rank
        return NotImplemented

    @override
    def __ge__(self, other):
        if isinstance(other, Severity):
            return self._rank >= other._rank
        return NotImplemented
