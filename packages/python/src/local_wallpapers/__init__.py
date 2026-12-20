"""local-wallpapers：扫描本机已有壁纸，返回 {壁纸名: 绝对路径} 字典。"""
from __future__ import annotations

from .core import (
    export_wallpapers,
    filter_wallpapers,
    get_wallpapers,
    reverse_wallpapers,
)
from .easter import DEVELOPER_TEXT, local_wallpaper_Developer
from .errors import (
    ThumbnailError,
    UnsupportedPlatformError,
    WallpaperError,
    WorkshopTimeoutError,
)
from .options import ThumbnailOptions, WallpaperOptions
from .thumbnail import make_video_thumbnail
from .workshop import open_workshop_item, wait_for_workshop_item, workshop_url

__version__ = "0.1.2"

__all__ = [
    "DEVELOPER_TEXT",
    "ThumbnailError",
    "ThumbnailOptions",
    "UnsupportedPlatformError",
    "WallpaperError",
    "WallpaperOptions",
    "WorkshopTimeoutError",
    "__version__",
    "export_wallpapers",
    "filter_wallpapers",
    "get_wallpapers",
    "local_wallpaper_Developer",
    "make_video_thumbnail",
    "open_workshop_item",
    "reverse_wallpapers",
    "wait_for_workshop_item",
    "workshop_url",
]
