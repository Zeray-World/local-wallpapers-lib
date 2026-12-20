"""Windows 平台路径解析：当前桌面壁纸、系统壁纸目录、Spotlight 缓存与 Steam 工坊目录。"""
from __future__ import annotations

import os
import re
import winreg
from typing import List, Optional

_WORKSHOP_APP_ID = "431960"
_LIBRARY_PATH_RE = re.compile(r'"path"\s+"([^"]+)"', re.IGNORECASE)


def _reg_value(root, subkey: str, name: str) -> Optional[str]:
    try:
        with winreg.OpenKey(root, subkey) as key:
            value, _ = winreg.QueryValueEx(key, name)
    except OSError:
        return None
    return value if isinstance(value, str) else None


def desktop_wallpaper() -> Optional[str]:
    """读取 HKCU\\Control Panel\\Desktop 的 Wallpaper 值，文件不存在时返回 None。"""
    value = _reg_value(winreg.HKEY_CURRENT_USER, r"Control Panel\Desktop", "Wallpaper")
    if not value:
        return None
    path = os.path.abspath(value)
    return path if os.path.isfile(path) else None


def system_dir() -> Optional[str]:
    root = os.environ.get("SystemRoot") or os.environ.get("WINDIR")
    if not root:
        return None
    return os.path.join(root, "Web", "Wallpaper")


def spotlight_dir() -> Optional[str]:
    local = os.environ.get("LOCALAPPDATA")
    if not local:
        return None
    return os.path.join(
        local,
        "Packages",
        "Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy",
        "LocalState",
        "Assets",
    )


def _library_folders(steam_root: str) -> List[str]:
    """解析 steamapps/libraryfolders.vdf 中登记的额外库目录。"""
    vdf = os.path.join(steam_root, "steamapps", "libraryfolders.vdf")
    try:
        with open(vdf, "r", encoding="utf-8", errors="ignore") as fh:
            text = fh.read()
    except OSError:
        return []
    return [match.replace("\\\\", "\\") for match in _LIBRARY_PATH_RE.findall(text)]


def workshop_dirs() -> List[str]:
    """定位所有已存在的 431960 工坊内容目录。"""
    roots: List[str] = []
    for root, subkey, name in (
        (winreg.HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
    ):
        value = _reg_value(root, subkey, name)
        if value:
            roots.append(os.path.normpath(value))
    program_files_x86 = os.environ.get("ProgramFiles(x86)")
    if program_files_x86:
        roots.append(os.path.join(program_files_x86, "Steam"))

    candidates: List[str] = []
    for steam in roots:
        if not os.path.isdir(steam):
            continue
        candidates.append(os.path.join(steam, "steamapps", "workshop", "content", _WORKSHOP_APP_ID))
        for library in _library_folders(steam):
            if os.path.isdir(library):
                candidates.append(
                    os.path.join(library, "steamapps", "workshop", "content", _WORKSHOP_APP_ID)
                )

    result: List[str] = []
    seen = set()
    for candidate in candidates:
        path = os.path.abspath(candidate)
        marker = os.path.normcase(path)
        if marker in seen or not os.path.isdir(path):
            continue
        seen.add(marker)
        result.append(path)
    return result
