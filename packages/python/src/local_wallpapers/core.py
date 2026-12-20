"""核心实现：壁纸扫描、反向、筛选与导出。"""
from __future__ import annotations

import errno
import json
import os
import shutil
import sys
from collections.abc import Mapping
from typing import Dict, Iterable, Iterator, List, NamedTuple, Optional, Set, Tuple

from .errors import UnsupportedPlatformError, WallpaperError
from .options import WallpaperOptions
from .platforms import hooks

IMAGE_EXTENSIONS = frozenset({".jpg", ".jpeg", ".png", ".bmp", ".gif", ".webp", ".tif", ".tiff"})
SOURCES = ("desktop", "system", "spotlight", "workshop", "extra")
_WORKSHOP_APP_ID = "431960"


class _Dirs(NamedTuple):
    desktop: Optional[str]
    system: Optional[str]
    spotlight: Optional[str]
    workshop: List[str]


def _require_wallpapers(wallpapers) -> None:
    """校验 {名: 路径} 映射，避免 None 或错误类型抛出难以理解的原始异常。"""
    if not isinstance(wallpapers, Mapping):
        raise WallpaperError(
            f"wallpapers must be a mapping of {{name: path}}, got {type(wallpapers).__name__}"
        )
    for name, path in wallpapers.items():
        if not isinstance(name, str) or not isinstance(path, str):
            raise WallpaperError(
                "wallpapers keys and values must be strings, "
                f"got {type(name).__name__}: {type(path).__name__}"
            )


def _require_options(options, expected_type) -> None:
    if options is not None and not isinstance(options, expected_type):
        raise WallpaperError(
            f"options must be a {expected_type.__name__} instance, got {type(options).__name__}"
        )


def _require_path(value, label: str) -> str:
    """校验路径参数非空且为字符串/路径对象。"""
    if not isinstance(value, (str, os.PathLike)):
        raise WallpaperError(f"{label} must be a string path, got {type(value).__name__}")
    text = os.fspath(value)
    if not isinstance(text, str):
        raise WallpaperError(f"{label} must be a text path")
    if not text.strip():
        raise WallpaperError(f"{label} must not be empty")
    return text


def _existing_file(value: Optional[str]) -> Optional[str]:
    if not value:
        return None
    path = os.path.abspath(value)
    return path if os.path.isfile(path) else None


def _existing_dir(value: Optional[str]) -> Optional[str]:
    if not value:
        return None
    path = os.path.abspath(value)
    return path if os.path.isdir(path) else None


def _unique_dirs(values: List[str]) -> List[str]:
    result: List[str] = []
    seen: Set[str] = set()
    for value in values:
        path = _existing_dir(value)
        if path is None:
            continue
        marker = os.path.normcase(path)
        if marker in seen:
            continue
        seen.add(marker)
        result.append(path)
    return result


def _resolve_dirs(options: WallpaperOptions) -> _Dirs:
    """按「显式覆盖优先，其次平台解析」的规则确定各来源目录。"""
    platform = hooks()
    if options.desktop_wallpaper is not None:
        desktop = _existing_file(options.desktop_wallpaper)
    else:
        desktop = _existing_file(platform.desktop_wallpaper()) if platform else None

    if options.system_dir is not None:
        system = _existing_dir(options.system_dir)
    else:
        system = _existing_dir(platform.system_dir()) if platform else None

    if options.spotlight_dir is not None:
        spotlight = _existing_dir(options.spotlight_dir)
    else:
        spotlight = _existing_dir(platform.spotlight_dir()) if platform else None

    if options.workshop_dirs:
        workshop = _unique_dirs(options.workshop_dirs)
    elif platform:
        workshop = _unique_dirs(platform.workshop_dirs())
    else:
        workshop = []

    return _Dirs(desktop=desktop, system=system, spotlight=spotlight, workshop=workshop)


def _has_image_extension(path: str) -> bool:
    return os.path.splitext(path)[1].lower() in IMAGE_EXTENSIONS


def _looks_like_image(path: str) -> bool:
    """用文件头魔数判断是否为支持的图片格式（Spotlight 缓存文件通常没有扩展名）。"""
    try:
        with open(path, "rb") as fh:
            head = fh.read(12)
    except OSError:
        return False
    if head[:3] == b"\xff\xd8\xff":
        return True
    if head[:8] == b"\x89PNG\r\n\x1a\n":
        return True
    if head[:6] in (b"GIF87a", b"GIF89a"):
        return True
    if head[:2] == b"BM":
        return True
    return head[:4] == b"RIFF" and head[8:12] == b"WEBP"


def _walk_images(directory: str) -> Iterator[str]:
    """按名称升序递归遍历目录，产出图片文件路径。"""
    try:
        names = sorted(os.listdir(directory))
    except OSError:
        return
    for name in names:
        full = os.path.join(directory, name)
        if os.path.isdir(full):
            yield from _walk_images(full)
        elif _has_image_extension(full):
            yield full


def _walk_spotlight(directory: str) -> Iterator[str]:
    try:
        names = sorted(os.listdir(directory))
    except OSError:
        return
    for name in names:
        full = os.path.join(directory, name)
        if os.path.isfile(full) and _looks_like_image(full):
            yield full


def _scan_workshop_dir(workshop_dir: str) -> Iterator[Tuple[str, str]]:
    """产出 (壁纸名, 主文件路径)，规则见 docs/SPEC.md 3.2。"""
    try:
        names = sorted(os.listdir(workshop_dir))
    except OSError:
        return
    for item in names:
        item_dir = os.path.join(workshop_dir, item)
        project_path = os.path.join(item_dir, "project.json")
        if not os.path.isdir(item_dir) or not os.path.isfile(project_path):
            continue
        try:
            with open(project_path, "r", encoding="utf-8-sig") as fh:
                project = json.load(fh)
        except (OSError, ValueError):
            continue
        if not isinstance(project, dict):
            continue

        title = project.get("title")
        title = title.strip() if isinstance(title, str) else ""
        ptype = project.get("type")
        ptype = ptype.lower() if isinstance(ptype, str) else ""
        file_field = project.get("file")
        file_field = file_field if isinstance(file_field, str) else ""
        preview_field = project.get("preview")
        preview_field = preview_field if isinstance(preview_field, str) else ""

        file_path = os.path.join(item_dir, file_field) if file_field else None
        preview_path = os.path.join(item_dir, preview_field or "preview.jpg")

        if ptype == "video":
            if file_path and os.path.isfile(file_path):
                primary = file_path
            elif os.path.isfile(preview_path):
                primary = preview_path
            else:
                continue
        else:
            if os.path.isfile(preview_path):
                primary = preview_path
            elif file_path and os.path.isfile(file_path):
                primary = file_path
            else:
                continue

        if title:
            name = title
        elif file_field:
            name = os.path.splitext(os.path.basename(file_field))[0]
        else:
            name = os.path.splitext(os.path.basename(primary))[0] or item

        yield name, primary


def _iter_raw(options: WallpaperOptions, dirs: _Dirs) -> Iterator[Tuple[str, str, str]]:
    """按固定来源顺序产出 (source, 基础名, 路径)。"""
    if options.include_desktop and dirs.desktop:
        yield "desktop", os.path.splitext(os.path.basename(dirs.desktop))[0], dirs.desktop

    if options.include_system and dirs.system:
        for path in _walk_images(dirs.system):
            yield "system", os.path.splitext(os.path.basename(path))[0], path

    if options.include_spotlight and dirs.spotlight:
        for path in _walk_spotlight(dirs.spotlight):
            yield "spotlight", os.path.splitext(os.path.basename(path))[0], path

    if options.include_workshop:
        for workshop_dir in dirs.workshop:
            for name, path in _scan_workshop_dir(workshop_dir):
                yield "workshop", name, path

    for extra in options.extra_dirs:
        extra_dir = _existing_dir(extra)
        if extra_dir is None:
            continue
        for path in _walk_images(extra_dir):
            yield "extra", os.path.splitext(os.path.basename(path))[0], path


def _unique_key(base: str, parent: str, taken: Set[str]) -> str:
    """重名时依次尝试 name (parent)、name (parent) 2、3 ..."""
    if base not in taken:
        return base
    candidate = f"{base} ({parent})"
    if candidate not in taken:
        return candidate
    index = 2
    while f"{candidate} {index}" in taken:
        index += 1
    return f"{candidate} {index}"


def get_wallpapers(options: Optional[WallpaperOptions] = None) -> Dict[str, str]:
    """扫描本机壁纸，返回按名称升序排列的 {壁纸名: 绝对路径} 字典。"""
    if sys.platform != "win32":
        raise UnsupportedPlatformError(
            f"wallpaper scanning is only implemented for Windows in v0.1.0 "
            f"(current platform: {sys.platform})"
        )
    _require_options(options, WallpaperOptions)
    opts = options or WallpaperOptions()
    dirs = _resolve_dirs(opts)
    taken: Set[str] = set()
    seen_paths: Set[str] = set()
    collected: Dict[str, str] = {}
    for _source, base_name, path in _iter_raw(opts, dirs):
        absolute = os.path.abspath(path)
        marker = os.path.normcase(absolute)
        if marker in seen_paths:
            continue
        seen_paths.add(marker)
        parent = os.path.basename(os.path.dirname(absolute))
        key = _unique_key(base_name, parent, taken)
        taken.add(key)
        collected[key] = absolute
    return {key: collected[key] for key in sorted(collected)}


def reverse_wallpapers(wallpapers: Dict[str, str]) -> Dict[str, str]:
    """把 {名: 路径} 反转为 {路径: 名}，路径重复时保留排序最靠前的名字。"""
    _require_wallpapers(wallpapers)
    reversed_map: Dict[str, str] = {}
    for name in sorted(wallpapers):
        path = wallpapers[name]
        if path not in reversed_map:
            reversed_map[path] = name
    return {path: reversed_map[path] for path in sorted(reversed_map)}


def _normalize_extensions(extensions) -> Optional[Set[str]]:
    if extensions is None:
        return None
    if isinstance(extensions, str):
        items = [extensions]
    elif isinstance(extensions, Iterable):
        items = list(extensions)
    else:
        raise WallpaperError(
            "extensions must be a string or a list of strings, "
            f"got {type(extensions).__name__}"
        )
    if not items:
        return None
    normalized: Set[str] = set()
    for item in items:
        if not isinstance(item, str):
            raise WallpaperError(
                f"extensions must contain strings, got {type(item).__name__}"
            )
        normalized.add("." + item.lstrip(".").lower())
    return normalized


def _is_under(path: str, directory: str) -> bool:
    root = os.path.normcase(os.path.abspath(directory)).rstrip("\\/") + os.sep
    return os.path.normcase(path).startswith(root)


def _classify_source(path: str, dirs: _Dirs) -> str:
    absolute = os.path.abspath(path)
    if dirs.desktop and os.path.normcase(absolute) == os.path.normcase(dirs.desktop):
        return "desktop"
    if dirs.system and _is_under(absolute, dirs.system):
        return "system"
    if dirs.spotlight and _is_under(absolute, dirs.spotlight):
        return "spotlight"
    for workshop_dir in dirs.workshop:
        if _is_under(absolute, workshop_dir):
            return "workshop"
    return "extra"


def filter_wallpapers(
    wallpapers: Dict[str, str],
    *,
    keyword: Optional[str] = None,
    source: Optional[str] = None,
    extensions=None,
    options: Optional[WallpaperOptions] = None,
) -> Dict[str, str]:
    """按关键词、来源、扩展名筛选壁纸字典，多个条件之间是「且」的关系。"""
    _require_wallpapers(wallpapers)
    if keyword is not None and not isinstance(keyword, str):
        raise WallpaperError(f"keyword must be a string, got {type(keyword).__name__}")
    _require_options(options, WallpaperOptions)
    if source is not None and source not in SOURCES:
        raise WallpaperError(
            f"unknown source: {source!r}; expected one of {', '.join(SOURCES)}"
        )
    wanted_extensions = _normalize_extensions(extensions)
    wanted_keyword = keyword.casefold() if keyword else None
    dirs = _resolve_dirs(options or WallpaperOptions()) if source is not None else None

    result: Dict[str, str] = {}
    for name, path in wallpapers.items():
        if wanted_keyword is not None:
            if wanted_keyword not in name.casefold() and wanted_keyword not in path.casefold():
                continue
        if dirs is not None and _classify_source(path, dirs) != source:
            continue
        if wanted_extensions is not None:
            if os.path.splitext(path)[1].lower() not in wanted_extensions:
                continue
        result[name] = path
    return {key: result[key] for key in sorted(result)}


def _copy_or_link(source: str, destination: str, mode: str) -> None:
    try:
        if mode == "hardlink":
            try:
                os.link(source, destination)
                return
            except OSError as exc:
                if exc.errno != errno.EXDEV:
                    raise
        shutil.copyfile(source, destination)
    except OSError as exc:
        if os.path.exists(destination):
            try:
                os.remove(destination)
            except OSError:
                pass
        raise WallpaperError(f"failed to export {source} -> {destination}: {exc}") from exc


def export_wallpapers(
    wallpapers: Dict[str, str], target_dir: str, mode: str = "copy"
) -> Dict[str, str]:
    """把本地壁纸复制或硬链接到目标目录，返回 {名: 新路径}。"""
    _require_wallpapers(wallpapers)
    if mode not in ("copy", "hardlink"):
        raise WallpaperError(f"unknown export mode: {mode!r}; expected 'copy' or 'hardlink'")
    target = os.path.abspath(_require_path(target_dir, "target_dir"))
    try:
        os.makedirs(target, exist_ok=True)
    except OSError as exc:
        raise WallpaperError(f"failed to create target directory {target}: {exc}") from exc

    used: Set[str] = set()
    result: Dict[str, str] = {}
    for name in sorted(wallpapers):
        source = wallpapers[name]
        if not os.path.isfile(source):
            raise WallpaperError(f"wallpaper file not found: {source}")
        base = os.path.basename(source)
        stem, ext = os.path.splitext(base)
        candidate = base
        index = 2
        while os.path.normcase(candidate) in used:
            candidate = f"{stem}_{index}{ext}"
            index += 1
        destination = os.path.join(target, candidate)
        if os.path.exists(destination):
            continue
        _copy_or_link(source, destination, mode)
        used.add(os.path.normcase(candidate))
        result[name] = destination
    return {key: result[key] for key in sorted(result)}
