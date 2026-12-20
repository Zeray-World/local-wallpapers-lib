//! Wallpaper Engine 创意工坊辅助：唤起官方页面、等待本地下载完成。
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use crate::core::{absolute, resolve_workshop_dirs};
use crate::error::Error;
use crate::options::WallpaperOptions;

fn validate_item_id(item_id: &str) -> Result<(), Error> {
    if item_id.is_empty() || !item_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Error::InvalidArgument(format!(
            "item_id must be a string of ASCII digits, got {item_id:?}"
        )));
    }
    Ok(())
}

/// 返回工坊条目的 Steam 官方页面链接。
pub fn workshop_url(item_id: &str) -> Result<String, Error> {
    validate_item_id(item_id)?;
    Ok(format!("steam://url/CommunityFilePage/{item_id}"))
}

/// 用系统默认方式打开工坊页面，不登录、不下载。
pub fn open_workshop_item(item_id: &str) -> Result<(), Error> {
    let url = workshop_url(item_id)?;
    #[cfg(windows)]
    let spawned = {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/c", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
    };
    #[cfg(target_os = "macos")]
    let spawned = std::process::Command::new("open").arg(&url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawned = std::process::Command::new("xdg-open").arg(&url).spawn();

    spawned
        .map(|_| ())
        .map_err(|err| Error::Other(format!("failed to open workshop page: {err}")))
}

/// 轮询本地工坊目录（默认间隔 1 秒），出现 project.json 后返回条目目录的绝对路径。
pub fn wait_for_workshop_item(item_id: &str, timeout: Duration) -> Result<PathBuf, Error> {
    wait_for_workshop_item_with(
        item_id,
        timeout,
        Duration::from_secs(1),
        &WallpaperOptions::default(),
    )
}

/// 带自定义间隔与目录覆盖的等待入口。
pub fn wait_for_workshop_item_with(
    item_id: &str,
    timeout: Duration,
    interval: Duration,
    options: &WallpaperOptions,
) -> Result<PathBuf, Error> {
    validate_item_id(item_id)?;
    let dirs = resolve_workshop_dirs(options);
    if dirs.is_empty() {
        return Err(Error::Other(
            "no Wallpaper Engine workshop directory found; is Steam / Wallpaper Engine installed?"
                .to_string(),
        ));
    }
    let interval = if interval.is_zero() {
        Duration::from_millis(10)
    } else {
        interval
    };
    let started = Instant::now();
    loop {
        for directory in &dirs {
            let item_dir = directory.join(item_id);
            if item_dir.join("project.json").is_file() {
                return Ok(absolute(&item_dir));
            }
        }
        let elapsed = started.elapsed();
        if elapsed >= timeout {
            return Err(Error::WorkshopTimeout(format!(
                "workshop item {item_id} did not appear within {} seconds",
                timeout.as_secs_f64()
            )));
        }
        thread::sleep(interval.min(timeout - elapsed));
    }
}
