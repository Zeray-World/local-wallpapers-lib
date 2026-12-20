//! local-wallpapers：扫描本机已有壁纸，返回 {壁纸名: 绝对路径} 字典。

mod core;
mod easter;
mod error;
mod json;
mod options;
mod platform;
#[cfg(feature = "thumbnail")]
mod thumbnail;
mod workshop;

pub use crate::core::{
    export_wallpapers, filter_wallpapers, get_wallpapers, get_wallpapers_with, reverse_wallpapers,
    IMAGE_EXTENSIONS, SOURCES,
};
pub use crate::easter::{local_wallpaper_Developer, DEVELOPER_TEXT};
pub use crate::error::Error;
pub use crate::options::{ExportMode, Filter, ThumbnailOptions, WallpaperOptions};
#[cfg(feature = "thumbnail")]
pub use crate::thumbnail::make_video_thumbnail;
pub use crate::workshop::{
    open_workshop_item, wait_for_workshop_item, wait_for_workshop_item_with, workshop_url,
};

pub const VERSION: &str = "0.1.2";
