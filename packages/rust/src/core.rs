//! 核心实现：壁纸扫描、反向、筛选与导出。
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use crate::error::Error;
use crate::json::Json;
use crate::options::{ExportMode, Filter, WallpaperOptions};
use crate::platform;

pub const IMAGE_EXTENSIONS: &[&str] = &[
    ".jpg", ".jpeg", ".png", ".bmp", ".gif", ".webp", ".tif", ".tiff",
];
pub const SOURCES: &[&str] = &["desktop", "system", "spotlight", "workshop", "extra"];

/// 转成绝对路径并在词法层面消除 "." 与 ".."，与 Python / Node 的行为对齐。
pub(crate) fn absolute(path: &Path) -> PathBuf {
    let base = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut result = PathBuf::new();
    for component in base.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            other => result.push(other.as_os_str()),
        }
    }
    result
}

fn path_key(path: &Path) -> String {
    let text = absolute(path).to_string_lossy().into_owned();
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text
    }
}

fn existing_file(value: Option<&Path>) -> Option<PathBuf> {
    let path = absolute(value?);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

fn existing_dir(value: Option<&Path>) -> Option<PathBuf> {
    let path = absolute(value?);
    if path.is_dir() {
        Some(path)
    } else {
        None
    }
}

fn unique_dirs(values: &[PathBuf]) -> Vec<PathBuf> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    for value in values {
        let Some(path) = existing_dir(Some(value.as_path())) else {
            continue;
        };
        if seen.insert(path_key(&path)) {
            result.push(path);
        }
    }
    result
}

pub(crate) struct ResolvedDirs {
    pub desktop: Option<PathBuf>,
    pub system: Option<PathBuf>,
    pub spotlight: Option<PathBuf>,
    pub workshop: Vec<PathBuf>,
}

/// 只解析工坊目录，避免无关的注册表查询。
pub(crate) fn resolve_workshop_dirs(options: &WallpaperOptions) -> Vec<PathBuf> {
    if !options.workshop_dirs.is_empty() {
        unique_dirs(&options.workshop_dirs)
    } else {
        unique_dirs(&platform::workshop_dirs())
    }
}

/// 按「显式覆盖优先，其次平台解析」的规则确定各来源目录。
pub(crate) fn resolve_dirs(options: &WallpaperOptions) -> ResolvedDirs {
    let desktop = match &options.desktop_wallpaper {
        Some(path) => existing_file(Some(path.as_path())),
        None => existing_file(platform::desktop_wallpaper().as_deref()),
    };
    let system = match &options.system_dir {
        Some(path) => existing_dir(Some(path.as_path())),
        None => existing_dir(platform::system_dir().as_deref()),
    };
    let spotlight = match &options.spotlight_dir {
        Some(path) => existing_dir(Some(path.as_path())),
        None => existing_dir(platform::spotlight_dir().as_deref()),
    };
    ResolvedDirs {
        desktop,
        system,
        spotlight,
        workshop: resolve_workshop_dirs(options),
    }
}

fn file_stem_of(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn has_image_extension(path: &Path) -> bool {
    match path.extension() {
        Some(extension) => {
            let dotted = format!(".{}", extension.to_string_lossy().to_lowercase());
            IMAGE_EXTENSIONS.contains(&dotted.as_str())
        }
        None => false,
    }
}

fn sorted_entries(directory: &Path) -> Vec<(String, PathBuf)> {
    let mut entries: Vec<(String, PathBuf)> = match fs::read_dir(directory) {
        Ok(reader) => reader
            .filter_map(|entry| entry.ok())
            .map(|entry| {
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    entry.path(),
                )
            })
            .collect(),
        Err(_) => return Vec::new(),
    };
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn walk_images(directory: &Path, out: &mut Vec<PathBuf>) {
    for (_, path) in sorted_entries(directory) {
        if path.is_dir() {
            walk_images(&path, out);
        } else if path.is_file() && has_image_extension(&path) {
            out.push(path);
        }
    }
}

/// 用文件头魔数判断是否为支持的图片格式（Spotlight 缓存文件通常没有扩展名）。
fn looks_like_image(path: &Path) -> bool {
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; 12];
    let Ok(read) = file.read(&mut head) else {
        return false;
    };
    let bytes = &head[..read];
    bytes.starts_with(&[0xff, 0xd8, 0xff])
        || bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(b"GIF87a")
        || bytes.starts_with(b"GIF89a")
        || bytes.starts_with(b"BM")
        || (bytes.starts_with(b"RIFF") && bytes.len() >= 12 && bytes[8..12] == b"WEBP"[..])
}

fn scan_workshop_dir(workshop_dir: &Path) -> Vec<(String, PathBuf)> {
    let mut items = Vec::new();
    for (item, item_dir) in sorted_entries(workshop_dir) {
        if !item_dir.is_dir() {
            continue;
        }
        let project_path = item_dir.join("project.json");
        if !project_path.is_file() {
            continue;
        }
        let Ok(text) = fs::read_to_string(&project_path) else {
            continue;
        };
        let text = text.trim_start_matches('\u{feff}');
        let Ok(project) = Json::parse(text) else {
            continue;
        };

        let title = project
            .get("title")
            .and_then(Json::as_str)
            .map(|value| value.trim().to_string())
            .unwrap_or_default();
        let ptype = project
            .get("type")
            .and_then(Json::as_str)
            .map(|value| value.to_lowercase())
            .unwrap_or_default();
        let file_field = project
            .get("file")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();
        let preview_field = project
            .get("preview")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string();

        let file_path = if file_field.is_empty() {
            None
        } else {
            Some(item_dir.join(&file_field))
        };
        let preview_name = if preview_field.is_empty() {
            "preview.jpg".to_string()
        } else {
            preview_field
        };
        let preview_path = item_dir.join(&preview_name);

        let primary: Option<PathBuf> = if ptype == "video" {
            match &file_path {
                Some(path) if path.is_file() => Some(path.clone()),
                _ if preview_path.is_file() => Some(preview_path.clone()),
                _ => None,
            }
        } else if preview_path.is_file() {
            Some(preview_path.clone())
        } else {
            file_path.clone().filter(|path| path.is_file())
        };
        let Some(primary) = primary else {
            continue;
        };

        let name = if !title.is_empty() {
            title
        } else if !file_field.is_empty() {
            file_stem_of(Path::new(&file_field))
        } else {
            let fallback = file_stem_of(&primary);
            if fallback.is_empty() {
                item
            } else {
                fallback
            }
        };
        items.push((name, primary));
    }
    items
}

fn iter_raw(options: &WallpaperOptions, dirs: &ResolvedDirs) -> Vec<(String, PathBuf)> {
    let mut entries = Vec::new();
    if options.include_desktop {
        if let Some(desktop) = &dirs.desktop {
            entries.push((file_stem_of(desktop), desktop.clone()));
        }
    }
    if options.include_system {
        if let Some(system) = &dirs.system {
            let mut files = Vec::new();
            walk_images(system, &mut files);
            for file in files {
                entries.push((file_stem_of(&file), file));
            }
        }
    }
    if options.include_spotlight {
        if let Some(spotlight) = &dirs.spotlight {
            for (_, file) in sorted_entries(spotlight) {
                if file.is_file() && looks_like_image(&file) {
                    entries.push((file_stem_of(&file), file));
                }
            }
        }
    }
    if options.include_workshop {
        for workshop_dir in &dirs.workshop {
            entries.extend(scan_workshop_dir(workshop_dir));
        }
    }
    for extra in &options.extra_dirs {
        if let Some(extra_dir) = existing_dir(Some(extra.as_path())) {
            let mut files = Vec::new();
            walk_images(&extra_dir, &mut files);
            for file in files {
                entries.push((file_stem_of(&file), file));
            }
        }
    }
    entries
}

fn unique_key(base: &str, parent: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(base) {
        return base.to_string();
    }
    let candidate = format!("{base} ({parent})");
    if !taken.contains(&candidate) {
        return candidate;
    }
    let mut index = 2;
    loop {
        let numbered = format!("{candidate} {index}");
        if !taken.contains(&numbered) {
            return numbered;
        }
        index += 1;
    }
}

/// 扫描本机壁纸，返回按名称升序排列的 {壁纸名: 绝对路径} 字典。
pub fn get_wallpapers() -> Result<BTreeMap<String, String>, Error> {
    get_wallpapers_with(&WallpaperOptions::default())
}

/// 带可选配置的扫描入口。
pub fn get_wallpapers_with(options: &WallpaperOptions) -> Result<BTreeMap<String, String>, Error> {
    if !cfg!(windows) {
        return Err(Error::UnsupportedPlatform(format!(
            "wallpaper scanning is only implemented for Windows in v0.1.0 (current platform: {})",
            std::env::consts::OS
        )));
    }
    let dirs = resolve_dirs(options);
    let mut taken: HashSet<String> = HashSet::new();
    let mut seen_paths: HashSet<String> = HashSet::new();
    let mut collected: BTreeMap<String, String> = BTreeMap::new();
    for (base, file) in iter_raw(options, &dirs) {
        let absolute_path = absolute(&file);
        let marker = path_key(&absolute_path);
        if !seen_paths.insert(marker) {
            continue;
        }
        let parent = absolute_path
            .parent()
            .and_then(|directory| directory.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let key = unique_key(&base, &parent, &taken);
        taken.insert(key.clone());
        collected.insert(key, absolute_path.to_string_lossy().into_owned());
    }
    Ok(collected)
}

/// 把 {名: 路径} 反转为 {路径: 名}，路径重复时保留排序最靠前的名字。
pub fn reverse_wallpapers(wallpapers: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut reversed: BTreeMap<String, String> = BTreeMap::new();
    for (name, path) in wallpapers {
        reversed.entry(path.clone()).or_insert_with(|| name.clone());
    }
    reversed
}

fn is_under(path: &Path, directory: &Path) -> bool {
    let root = path_key(directory);
    let root = root.trim_end_matches(['\\', '/']);
    let candidate = path_key(path);
    let separator = if cfg!(windows) { '\\' } else { '/' };
    candidate.starts_with(&format!("{root}{separator}"))
}

fn classify_source(path: &Path, dirs: &ResolvedDirs) -> &'static str {
    let absolute_path = absolute(path);
    if let Some(desktop) = &dirs.desktop {
        if path_key(&absolute_path) == path_key(desktop) {
            return "desktop";
        }
    }
    if let Some(system) = &dirs.system {
        if is_under(&absolute_path, system) {
            return "system";
        }
    }
    if let Some(spotlight) = &dirs.spotlight {
        if is_under(&absolute_path, spotlight) {
            return "spotlight";
        }
    }
    for workshop_dir in &dirs.workshop {
        if is_under(&absolute_path, workshop_dir) {
            return "workshop";
        }
    }
    "extra"
}

/// 按关键词、来源、扩展名筛选壁纸字典，多个条件之间是「且」的关系。
pub fn filter_wallpapers(
    wallpapers: &BTreeMap<String, String>,
    filter: &Filter,
) -> Result<BTreeMap<String, String>, Error> {
    if let Some(source) = &filter.source {
        if !SOURCES.contains(&source.as_str()) {
            return Err(Error::InvalidArgument(format!(
                "unknown source: {:?}; expected one of {}",
                source,
                SOURCES.join(", ")
            )));
        }
    }
    let wanted_extensions: Option<HashSet<String>> = filter.extensions.as_ref().and_then(|exts| {
        if exts.is_empty() {
            None
        } else {
            Some(
                exts.iter()
                    .map(|ext| format!(".{}", ext.trim_start_matches('.').to_lowercase()))
                    .collect(),
            )
        }
    });
    let wanted_keyword = filter
        .keyword
        .as_ref()
        .filter(|keyword| !keyword.is_empty())
        .map(|keyword| keyword.to_lowercase());

    let default_options = WallpaperOptions::default();
    let dirs = if filter.source.is_some() {
        Some(resolve_dirs(
            filter.options.as_ref().unwrap_or(&default_options),
        ))
    } else {
        None
    };

    let mut result = BTreeMap::new();
    for (name, path) in wallpapers {
        if let Some(keyword) = &wanted_keyword {
            if !name.to_lowercase().contains(keyword) && !path.to_lowercase().contains(keyword) {
                continue;
            }
        }
        if let (Some(source), Some(resolved)) = (&filter.source, &dirs) {
            if classify_source(Path::new(path), resolved) != source.as_str() {
                continue;
            }
        }
        if let Some(extensions) = &wanted_extensions {
            let extension = Path::new(path)
                .extension()
                .map(|ext| format!(".{}", ext.to_string_lossy().to_lowercase()))
                .unwrap_or_default();
            if !extensions.contains(&extension) {
                continue;
            }
        }
        result.insert(name.clone(), path.clone());
    }
    Ok(result)
}

fn copy_or_link(source: &Path, destination: &Path, mode: ExportMode) -> Result<(), Error> {
    let outcome = match mode {
        ExportMode::Hardlink => match fs::hard_link(source, destination) {
            Ok(()) => Ok(()),
            // EXDEV / ERROR_NOT_SAME_DEVICE：跨盘时回退为拷贝
            Err(err) if err.raw_os_error() == Some(17) => fs::copy(source, destination).map(|_| ()),
            Err(err) => Err(err),
        },
        ExportMode::Copy => fs::copy(source, destination).map(|_| ()),
    };
    if let Err(err) = outcome {
        let _ = fs::remove_file(destination);
        return Err(Error::Other(format!(
            "failed to export {} -> {}: {err}",
            source.display(),
            destination.display()
        )));
    }
    Ok(())
}

/// 把本地壁纸复制或硬链接到目标目录，返回 {名: 新路径}。
pub fn export_wallpapers(
    wallpapers: &BTreeMap<String, String>,
    target_dir: impl AsRef<Path>,
    mode: ExportMode,
) -> Result<BTreeMap<String, String>, Error> {
    let target_input = target_dir.as_ref();
    if target_input.as_os_str().to_string_lossy().trim().is_empty() {
        return Err(Error::InvalidArgument(
            "target_dir must not be empty".to_string(),
        ));
    }
    let target = absolute(target_input);
    fs::create_dir_all(&target).map_err(|err| {
        Error::Other(format!(
            "failed to create target directory {}: {err}",
            target.display()
        ))
    })?;

    let mut used: HashSet<String> = HashSet::new();
    let mut result: BTreeMap<String, String> = BTreeMap::new();
    for (name, source) in wallpapers {
        let source_path = Path::new(source);
        if !source_path.is_file() {
            return Err(Error::Other(format!("wallpaper file not found: {source}")));
        }
        let base = source_path
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        let extension = source_path
            .extension()
            .map(|value| format!(".{}", value.to_string_lossy()))
            .unwrap_or_default();
        let stem = base.strip_suffix(&extension).unwrap_or(&base).to_string();
        let mut candidate = base.clone();
        let mut index = 2;
        while used.contains(&candidate.to_lowercase()) {
            candidate = format!("{stem}_{index}{extension}");
            index += 1;
        }
        let destination = target.join(&candidate);
        if destination.exists() {
            continue;
        }
        copy_or_link(source_path, &destination, mode)?;
        used.insert(candidate.to_lowercase());
        result.insert(name.clone(), destination.to_string_lossy().into_owned());
    }
    Ok(result)
}
