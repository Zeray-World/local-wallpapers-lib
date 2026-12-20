"""local-wallpapers 的错误类型。"""


class WallpaperError(Exception):
    """本库所有错误的基类。"""


class UnsupportedPlatformError(WallpaperError):
    """当前平台没有可用的壁纸扫描器时抛出。"""


class ThumbnailError(WallpaperError):
    """视频缩略图生成失败时抛出。"""


class WorkshopTimeoutError(WallpaperError):
    """等待创意工坊条目出现超时时抛出。"""
