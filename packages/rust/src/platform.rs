//! 平台解析：Windows 上读取注册表与环境变量，其他平台返回空结果。

#[cfg(windows)]
mod imp {
    use std::collections::HashSet;
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};

    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
    };

    const WORKSHOP_APP_ID: &str = "431960";

    fn read_registry(hive: HKEY, subkey: &str, value: &str) -> Option<String> {
        let subkey_w: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
        let value_w: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();

        let mut size: u32 = 0;
        let status = unsafe {
            RegGetValueW(
                hive,
                subkey_w.as_ptr(),
                value_w.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut size,
            )
        };
        if status != 0 || size == 0 {
            return None;
        }

        let mut buffer = vec![0u16; (size as usize).div_ceil(2) + 1];
        let mut buffer_size = (buffer.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(
                hive,
                subkey_w.as_ptr(),
                value_w.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr() as *mut _,
                &mut buffer_size,
            )
        };
        if status != 0 {
            return None;
        }
        let length = (buffer_size as usize / 2).min(buffer.len());
        let end = buffer[..length]
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(length);
        String::from_utf16(&buffer[..end]).ok()
    }

    pub fn desktop_wallpaper() -> Option<PathBuf> {
        let value = read_registry(HKEY_CURRENT_USER, r"Control Panel\Desktop", "Wallpaper")?;
        let path = PathBuf::from(value);
        if path.is_file() {
            Some(path)
        } else {
            None
        }
    }

    pub fn system_dir() -> Option<PathBuf> {
        let root = env::var_os("SystemRoot").or_else(|| env::var_os("WINDIR"))?;
        Some(PathBuf::from(root).join("Web").join("Wallpaper"))
    }

    pub fn spotlight_dir() -> Option<PathBuf> {
        let local = env::var_os("LOCALAPPDATA")?;
        Some(
            PathBuf::from(local)
                .join("Packages")
                .join("Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy")
                .join("LocalState")
                .join("Assets"),
        )
    }

    /// 解析 steamapps/libraryfolders.vdf 中登记的额外库目录。
    fn library_folders(steam_root: &Path) -> Vec<String> {
        let vdf = steam_root.join("steamapps").join("libraryfolders.vdf");
        let Ok(text) = fs::read_to_string(vdf) else {
            return Vec::new();
        };
        let mut result = Vec::new();
        let mut rest = text.as_str();
        while let Some(index) = rest.find("\"path\"") {
            rest = &rest[index + 6..];
            let trimmed = rest.trim_start();
            let Some(after_quote) = trimmed.strip_prefix('"') else {
                continue;
            };
            if let Some(end) = after_quote.find('"') {
                result.push(after_quote[..end].replace("\\\\", "\\"));
                rest = &after_quote[end + 1..];
            }
        }
        result
    }

    pub fn workshop_dirs() -> Vec<PathBuf> {
        let mut roots: Vec<PathBuf> = Vec::new();
        if let Some(value) = read_registry(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath")
        {
            roots.push(PathBuf::from(value));
        }
        for subkey in [r"SOFTWARE\WOW6432Node\Valve\Steam", r"SOFTWARE\Valve\Steam"] {
            if let Some(value) = read_registry(HKEY_LOCAL_MACHINE, subkey, "InstallPath") {
                roots.push(PathBuf::from(value));
            }
        }
        if let Some(program_files_x86) = env::var_os("ProgramFiles(x86)") {
            roots.push(PathBuf::from(program_files_x86).join("Steam"));
        }

        let mut candidates: Vec<PathBuf> = Vec::new();
        for steam in &roots {
            if !steam.is_dir() {
                continue;
            }
            candidates.push(
                steam
                    .join("steamapps")
                    .join("workshop")
                    .join("content")
                    .join(WORKSHOP_APP_ID),
            );
            for library in library_folders(steam) {
                let library_path = PathBuf::from(library);
                if library_path.is_dir() {
                    candidates.push(
                        library_path
                            .join("steamapps")
                            .join("workshop")
                            .join("content")
                            .join(WORKSHOP_APP_ID),
                    );
                }
            }
        }

        let mut result = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for candidate in candidates {
            if !candidate.is_dir() {
                continue;
            }
            let marker = candidate.to_string_lossy().to_lowercase();
            if seen.insert(marker) {
                result.push(candidate);
            }
        }
        result
    }
}

#[cfg(not(windows))]
mod imp {
    use std::path::PathBuf;

    pub fn desktop_wallpaper() -> Option<PathBuf> {
        None
    }

    pub fn system_dir() -> Option<PathBuf> {
        None
    }

    pub fn spotlight_dir() -> Option<PathBuf> {
        None
    }

    pub fn workshop_dirs() -> Vec<PathBuf> {
        Vec::new()
    }
}

pub use imp::{desktop_wallpaper, spotlight_dir, system_dir, workshop_dirs};
