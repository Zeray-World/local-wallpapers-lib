//! 视频缩略图：调用系统 ffmpeg / ffprobe 生成单张 JPG。
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::core::absolute;
use crate::error::Error;
use crate::options::ThumbnailOptions;

fn find_in_path(name: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    let suffixes: &[&str] = if cfg!(windows) { &[".exe", ""] } else { &[""] };
    for directory in env::split_paths(&path_var) {
        for suffix in suffixes {
            let candidate = directory.join(format!("{name}{suffix}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_tool(explicit: Option<&PathBuf>, name: &str, option_name: &str) -> Result<PathBuf, Error> {
    if let Some(path) = explicit {
        if !path.as_os_str().is_empty() {
            if path.is_file() {
                return Ok(path.clone());
            }
            return Err(Error::Thumbnail(format!(
                "{name} not found: {}",
                path.display()
            )));
        }
    }
    find_in_path(name).ok_or_else(|| {
        Error::Thumbnail(format!(
            "{name} not found in PATH; install ffmpeg or set {option_name} explicitly"
        ))
    })
}

fn command(tool: &Path) -> Command {
    let mut cmd = Command::new(tool);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn stderr_detail(output: &Output) -> String {
    let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if detail.is_empty() {
        "unknown error".to_string()
    } else {
        detail
    }
}

fn probe_duration(ffprobe: &Path, video: &Path) -> Result<f64, Error> {
    let output = command(ffprobe)
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
        ])
        .arg(video)
        .output()
        .map_err(|err| Error::Thumbnail(format!("failed to run ffprobe: {err}")))?;
    if !output.status.success() {
        return Err(Error::Thumbnail(format!(
            "ffprobe failed for {}: {}",
            video.display(),
            stderr_detail(&output)
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let first = stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    let duration: f64 = first
        .parse()
        .map_err(|_| Error::Thumbnail(format!("could not read duration of {}", video.display())))?;
    if !duration.is_finite() || duration <= 0.0 {
        return Err(Error::Thumbnail(format!(
            "invalid video duration for {}: {duration}",
            video.display()
        )));
    }
    Ok(duration)
}

fn capture(ffmpeg: &Path, video: &Path, output: &Path, timestamp: f64) -> Result<(), Error> {
    let result = command(ffmpeg)
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-ss",
        ])
        .arg(format!("{timestamp:.3}"))
        .arg("-i")
        .arg(video)
        .args(["-frames:v", "1", "-q:v", "2"])
        .arg(output)
        .output()
        .map_err(|err| Error::Thumbnail(format!("failed to run ffmpeg: {err}")))?;
    if !result.status.success() {
        return Err(Error::Thumbnail(format!(
            "ffmpeg failed for {}: {}",
            video.display(),
            stderr_detail(&result)
        )));
    }
    let size = fs::metadata(output).map(|meta| meta.len()).unwrap_or(0);
    if !output.is_file() || size == 0 {
        return Err(Error::Thumbnail(format!(
            "ffmpeg produced no thumbnail for {}",
            video.display()
        )));
    }
    Ok(())
}

/// 为视频生成 JPG 缩略图并返回其绝对路径。
pub fn make_video_thumbnail(
    video_path: impl AsRef<Path>,
    options: Option<&ThumbnailOptions>,
) -> Result<PathBuf, Error> {
    let defaults = ThumbnailOptions::default();
    let opts = options.unwrap_or(&defaults);
    let video_input = video_path.as_ref();
    if video_input.as_os_str().to_string_lossy().trim().is_empty() {
        return Err(Error::InvalidArgument(
            "video_path must not be empty".to_string(),
        ));
    }
    let video = absolute(video_input);
    if !video.is_file() {
        return Err(Error::Thumbnail(format!(
            "video not found: {}",
            video.display()
        )));
    }
    let ffmpeg = find_tool(opts.ffmpeg_path.as_ref(), "ffmpeg", "ffmpeg_path")?;
    let ffprobe = find_tool(opts.ffprobe_path.as_ref(), "ffprobe", "ffprobe_path")?;

    let output = match &opts.output_path {
        Some(path) => absolute(path),
        None => {
            let stem = video
                .file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default();
            video
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(format!("{stem}.thumbnail.jpg"))
        }
    };
    if output.exists() && !opts.overwrite {
        return Err(Error::Thumbnail(format!(
            "output already exists: {} (set overwrite=true to replace it)",
            output.display()
        )));
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            Error::Thumbnail(format!(
                "failed to create output directory {}: {err}",
                parent.display()
            ))
        })?;
    }

    let duration = probe_duration(&ffprobe, &video)?;
    let timestamp = if duration < 1.0 {
        0.0
    } else {
        (duration * 0.1).min(5.0)
    };
    let outcome = match capture(&ffmpeg, &video, &output, timestamp) {
        Ok(()) => Ok(()),
        Err(err) => {
            if timestamp <= 0.0 {
                Err(err)
            } else {
                capture(&ffmpeg, &video, &output, 0.0)
            }
        }
    };
    if let Err(err) = outcome {
        let _ = fs::remove_file(&output);
        return Err(err);
    }
    Ok(output)
}
