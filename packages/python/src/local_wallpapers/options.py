"""可选的配置对象，所有字段都有默认值。"""
from __future__ import annotations

import os
from dataclasses import dataclass, field
from typing import List, Optional

from .errors import WallpaperError


def _check_path_list(value, label: str) -> None:
    if isinstance(value, (str, bytes)) or not isinstance(value, (list, tuple)):
        raise WallpaperError(
            f"{label} must be a list of directory paths, got {type(value).__name__}"
        )
    for item in value:
        if not isinstance(item, (str, os.PathLike)):
            raise WallpaperError(
                f"{label} must contain string paths, got {type(item).__name__}"
            )


def _check_optional_path(value, label: str) -> None:
    if value is not None and not isinstance(value, (str, os.PathLike)):
        raise WallpaperError(
            f"{label} must be a string path or None, got {type(value).__name__}"
        )


@dataclass
class WallpaperOptions:
    """get_wallpapers / filter_wallpapers / wait_for_workshop_item 的可选配置。"""

    include_desktop: bool = True
    include_system: bool = True
    include_spotlight: bool = True
    include_workshop: bool = True
    extra_dirs: List[str] = field(default_factory=list)
    desktop_wallpaper: Optional[str] = None
    system_dir: Optional[str] = None
    spotlight_dir: Optional[str] = None
    workshop_dirs: List[str] = field(default_factory=list)

    def __post_init__(self) -> None:
        _check_path_list(self.extra_dirs, "extra_dirs")
        _check_path_list(self.workshop_dirs, "workshop_dirs")
        _check_optional_path(self.desktop_wallpaper, "desktop_wallpaper")
        _check_optional_path(self.system_dir, "system_dir")
        _check_optional_path(self.spotlight_dir, "spotlight_dir")


@dataclass
class ThumbnailOptions:
    """make_video_thumbnail 的可选配置。"""

    output_path: Optional[str] = None
    overwrite: bool = False
    ffmpeg_path: Optional[str] = None
    ffprobe_path: Optional[str] = None

    def __post_init__(self) -> None:
        _check_optional_path(self.output_path, "output_path")
        _check_optional_path(self.ffmpeg_path, "ffmpeg_path")
        _check_optional_path(self.ffprobe_path, "ffprobe_path")
