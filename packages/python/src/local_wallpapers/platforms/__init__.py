"""平台适配层：Windows 提供注册表与环境变量解析，其余平台没有系统级解析能力。"""
from __future__ import annotations

import sys

if sys.platform == "win32":
    from . import windows as _impl
else:  # pragma: no cover - 非 Windows 平台
    _impl = None


def hooks():
    """返回当前平台的解析模块；没有系统级解析能力时返回 None。"""
    return _impl
