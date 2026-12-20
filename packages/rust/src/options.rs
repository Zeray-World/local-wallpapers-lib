//! 可选的配置对象，所有字段都有默认值。
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct WallpaperOptions {
    pub include_desktop: bool,
    pub include_system: bool,
    pub include_spotlight: bool,
    pub include_workshop: bool,
    pub extra_dirs: Vec<PathBuf>,
    pub desktop_wallpaper: Option<PathBuf>,
    pub system_dir: Option<PathBuf>,
    pub spotlight_dir: Option<PathBuf>,
    pub workshop_dirs: Vec<PathBuf>,
}

impl Default for WallpaperOptions {
    fn default() -> Self {
        Self {
            include_desktop: true,
            include_system: true,
            include_spotlight: true,
            include_workshop: true,
            extra_dirs: Vec::new(),
            desktop_wallpaper: None,
            system_dir: None,
            spotlight_dir: None,
            workshop_dirs: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExportMode {
    #[default]
    Copy,
    Hardlink,
}

#[derive(Debug, Clone, Default)]
pub struct Filter {
    pub keyword: Option<String>,
    pub source: Option<String>,
    pub extensions: Option<Vec<String>>,
    pub options: Option<WallpaperOptions>,
}

impl Filter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keyword = Some(keyword.into());
        self
    }

    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    pub fn extensions<I, S>(mut self, extensions: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extensions = Some(extensions.into_iter().map(Into::into).collect());
        self
    }

    pub fn options(mut self, options: &WallpaperOptions) -> Self {
        self.options = Some(options.clone());
        self
    }
}

#[derive(Debug, Clone, Default)]
pub struct ThumbnailOptions {
    pub output_path: Option<PathBuf>,
    pub overwrite: bool,
    pub ffmpeg_path: Option<PathBuf>,
    pub ffprobe_path: Option<PathBuf>,
}
