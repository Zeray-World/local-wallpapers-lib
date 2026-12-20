//! 视频缩略图：调用系统 ffmpeg / ffprobe 生成单张 JPG。
use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::core::absolute;
use crate::error::Error;
use crate::options::ThumbnailOptions;

const PROCESS_TIMEOUT: Duration = Duration::from_secs(120);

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

fn find_tool(
    explicit: Option<&PathBuf>,
    name: &str,
    option_name: &str,
    required: bool,
) -> Result<Option<PathBuf>, Error> {
    if let Some(path) = explicit {
        if !path.as_os_str().is_empty() {
            if path.is_file() {
                return Ok(Some(path.clone()));
            }
            return Err(Error::Thumbnail(format!(
                "{name} not found: {}",
                path.display()
            )));
        }
    }
    let found = find_in_path(name);
    if found.is_none() && required {
        return Err(Error::Thumbnail(format!(
            "{name} not found in PATH; install ffmpeg or set {option_name} explicitly"
        )));
    }
    Ok(found)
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

/// 运行子进程并带上超时看门狗，避免 ffmpeg 卡死时整个调用无限阻塞。
fn run_with_timeout(cmd: &mut Command, timeout: Duration) -> Result<Output, String> {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|err| err.to_string())?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("timed out after {} seconds", timeout.as_secs()));
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(err) => {
                let _ = child.kill();
                return Err(err.to_string());
            }
        }
    }
    child.wait_with_output().map_err(|err| err.to_string())
}

fn stderr_detail(output: &Output) -> String {
    let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if detail.is_empty() {
        "unknown error".to_string()
    } else {
        detail
    }
}

fn duration_from_ffprobe(ffprobe: &Path, video: &Path) -> Result<f64, Error> {
    let mut cmd = command(ffprobe);
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
    ])
    .arg(video);
    let output = run_with_timeout(&mut cmd, PROCESS_TIMEOUT)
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

fn parse_ffmpeg_duration(text: &str) -> Option<f64> {
    let index = text.find("Duration:")?;
    let rest = text[index + "Duration:".len()..].trim_start();
    let token = rest.split(|c: char| c == ',' || c.is_whitespace()).next()?;
    let mut parts = token.split(':');
    let hours: f64 = parts.next()?.parse().ok()?;
    let minutes: f64 = parts.next()?.parse().ok()?;
    let seconds: f64 = parts.next()?.parse().ok()?;
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

/// ffprobe 不可用或失败时，从 `ffmpeg -i` 的输出里解析时长。
fn duration_from_ffmpeg(ffmpeg: &Path, video: &Path) -> Result<f64, Error> {
    let mut cmd = command(ffmpeg);
    cmd.args(["-nostdin", "-hide_banner", "-i"]).arg(video);
    let output = run_with_timeout(&mut cmd, PROCESS_TIMEOUT)
        .map_err(|err| Error::Thumbnail(format!("failed to run ffmpeg: {err}")))?;
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stderr),
        String::from_utf8_lossy(&output.stdout)
    );
    let Some(duration) = parse_ffmpeg_duration(&text) else {
        let detail = text
            .lines()
            .map(str::trim)
            .rev()
            .find(|line| !line.is_empty())
            .unwrap_or("unknown error");
        return Err(Error::Thumbnail(format!(
            "could not read a valid duration from {}: {detail}",
            video.display()
        )));
    };
    if !duration.is_finite() || duration <= 0.0 {
        return Err(Error::Thumbnail(format!(
            "invalid video duration for {}: {duration}",
            video.display()
        )));
    }
    Ok(duration)
}

fn probe_duration(ffprobe: Option<&Path>, ffmpeg: &Path, video: &Path) -> Result<f64, Error> {
    if let Some(tool) = ffprobe {
        if let Ok(duration) = duration_from_ffprobe(tool, video) {
            return Ok(duration);
        }
    }
    duration_from_ffmpeg(ffmpeg, video)
}

fn capture(ffmpeg: &Path, video: &Path, output: &Path, timestamp: f64) -> Result<(), Error> {
    let mut cmd = command(ffmpeg);
    cmd.args([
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
    .arg(output);
    let result = run_with_timeout(&mut cmd, PROCESS_TIMEOUT)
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
    let mut head = [0u8; 3];
    let is_jpeg = fs::File::open(output)
        .and_then(|mut file| file.read_exact(&mut head))
        .map(|_| head == [0xff, 0xd8, 0xff])
        .unwrap_or(false);
    if !is_jpeg {
        return Err(Error::Thumbnail(format!(
            "ffmpeg output is not a valid JPEG for {}",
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
    let ffmpeg = find_tool(opts.ffmpeg_path.as_ref(), "ffmpeg", "ffmpeg_path", true)?
        .expect("required tool");
    // ffprobe 是可选的：没有时回退到 ffmpeg 解析时长
    let ffprobe = find_tool(opts.ffprobe_path.as_ref(), "ffprobe", "ffprobe_path", false)?;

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

    let duration = probe_duration(ffprobe.as_deref(), &ffmpeg, &video)?;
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
