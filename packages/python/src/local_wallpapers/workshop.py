"""Wallpaper Engine 创意工坊辅助：唤起官方页面、等待本地下载完成。"""
from __future__ import annotations

import math
import os
import subprocess
import sys
import time
from typing import Optional

from .core import _require_options, _resolve_dirs
from .errors import WallpaperError, WorkshopTimeoutError
from .options import WallpaperOptions


def _require_seconds(value, label: str) -> float:
    """校验超时/轮询间隔为数值且不是 NaN，避免死循环或原始 TypeError。"""
    if isinstance(value, bool) or not isinstance(value, (int, float)) or math.isnan(value):
        raise WallpaperError(f"{label} must be a number of seconds, got {value!r}")
    return float(value)


def _validate_item_id(item_id: str) -> None:
    if (
        not isinstance(item_id, str)
        or not item_id
        or not item_id.isascii()
        or not item_id.isdigit()
    ):
        raise WallpaperError(f"item_id must be a string of ASCII digits, got {item_id!r}")


def workshop_url(item_id: str) -> str:
    """返回工坊条目的 Steam 官方页面链接。"""
    _validate_item_id(item_id)
    return f"steam://url/CommunityFilePage/{item_id}"


def open_workshop_item(item_id: str) -> None:
    """用系统默认方式打开工坊页面，不登录、不下载。"""
    url = workshop_url(item_id)
    try:
        if sys.platform == "win32":
            os.startfile(url)  # type: ignore[attr-defined]
        elif sys.platform == "darwin":
            subprocess.Popen(["open", url])
        else:
            subprocess.Popen(["xdg-open", url])
    except OSError as exc:
        raise WallpaperError(f"failed to open workshop page: {exc}") from exc


def wait_for_workshop_item(
    item_id: str,
    timeout: float = 300,
    interval: float = 1.0,
    options: Optional[WallpaperOptions] = None,
) -> str:
    """轮询本地工坊目录，出现 project.json 后返回条目目录的绝对路径。"""
    _validate_item_id(item_id)
    timeout = _require_seconds(timeout, "timeout")
    interval = _require_seconds(interval, "interval")
    _require_options(options, WallpaperOptions)
    dirs = _resolve_dirs(options or WallpaperOptions()).workshop
    if not dirs:
        raise WallpaperError(
            "no Wallpaper Engine workshop directory found; is Steam / Wallpaper Engine installed?"
        )
    deadline = time.monotonic() + max(timeout, 0.0)
    while True:
        for workshop_dir in dirs:
            item_dir = os.path.join(workshop_dir, item_id)
            if os.path.isfile(os.path.join(item_dir, "project.json")):
                return os.path.abspath(item_dir)
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise WorkshopTimeoutError(
                f"workshop item {item_id} did not appear within {timeout} seconds"
            )
        time.sleep(min(max(interval, 0.01), remaining))
