//! 视频缩略图测试（需要本机可用的 ffmpeg / ffprobe）。
#![cfg(feature = "thumbnail")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use local_wallpapers::{make_video_thumbnail, Error, ThumbnailOptions};

fn has_tool(name: &str) -> bool {
    Command::new(name)
        .arg("-version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn tools_available() -> bool {
    has_tool("ffmpeg") && has_tool("ffprobe")
}

fn temp_dir(tag: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "local-wallpapers-rs-thumb-{tag}-{}-{stamp}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn make_video(path: &Path, duration: f64) {
    let status = Command::new("ffmpeg")
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            &format!("testsrc=duration={duration}:size=160x120:rate=10"),
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(path)
        .status()
        .expect("run ffmpeg");
    assert!(status.success(), "ffmpeg failed to create test video");
}

#[test]
fn default_output_and_overwrite() {
    if !tools_available() {
        eprintln!("skip: ffmpeg/ffprobe not available");
        return;
    }
    let work = temp_dir("default");
    let video = work.join("clip.mp4");
    make_video(&video, 2.0);

    let thumbnail = make_video_thumbnail(&video, None).expect("thumbnail");
    assert_eq!(thumbnail, work.join("clip.thumbnail.jpg"));
    let bytes = fs::read(&thumbnail).expect("read thumbnail");
    assert_eq!(&bytes[..3], &[0xff, 0xd8, 0xff]);

    assert!(matches!(
        make_video_thumbnail(&video, None),
        Err(Error::Thumbnail(_))
    ));
    let overwrite = ThumbnailOptions {
        overwrite: true,
        ..Default::default()
    };
    assert_eq!(
        make_video_thumbnail(&video, Some(&overwrite)).expect("overwrite"),
        thumbnail
    );
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn custom_output_creates_parents() {
    if !tools_available() {
        eprintln!("skip: ffmpeg/ffprobe not available");
        return;
    }
    let work = temp_dir("custom");
    let video = work.join("clip.mp4");
    make_video(&video, 2.0);
    let output = work.join("nested").join("dir").join("thumb.jpg");
    let options = ThumbnailOptions {
        output_path: Some(output.clone()),
        ..Default::default()
    };
    let result = make_video_thumbnail(&video, Some(&options)).expect("thumbnail");
    assert_eq!(result, output);
    assert!(output.is_file());
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn falls_back_to_ffmpeg_when_ffprobe_is_broken() {
    if !tools_available() {
        eprintln!("skip: ffmpeg/ffprobe not available");
        return;
    }
    let work = temp_dir("fallback");
    let video = work.join("clip.mp4");
    make_video(&video, 2.0);
    let fake_probe = work.join("fake-ffprobe.exe");
    fs::write(&fake_probe, b"not an executable").expect("write");
    let options = ThumbnailOptions {
        ffprobe_path: Some(fake_probe),
        ..Default::default()
    };
    let thumbnail = make_video_thumbnail(&video, Some(&options)).expect("thumbnail");
    assert!(thumbnail.is_file());
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn short_video_falls_back_to_start() {
    if !tools_available() {
        eprintln!("skip: ffmpeg/ffprobe not available");
        return;
    }
    let work = temp_dir("short");
    let video = work.join("short.mp4");
    make_video(&video, 0.5);
    let thumbnail = make_video_thumbnail(&video, None).expect("thumbnail");
    assert!(thumbnail.is_file());
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn empty_video_path_raises() {
    let result = make_video_thumbnail("", None);
    assert!(matches!(result, Err(Error::InvalidArgument(_))));
}

#[test]
fn missing_video_raises() {
    let work = temp_dir("missing");
    let result = make_video_thumbnail(work.join("missing.mp4"), None);
    assert!(matches!(result, Err(Error::Thumbnail(_))));
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn corrupt_video_raises() {
    if !tools_available() {
        eprintln!("skip: ffmpeg/ffprobe not available");
        return;
    }
    let work = temp_dir("corrupt");
    let broken = work.join("broken.mp4");
    fs::write(&broken, b"definitely not a video").expect("write");
    let result = make_video_thumbnail(&broken, None);
    assert!(matches!(result, Err(Error::Thumbnail(_))));
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn missing_explicit_ffmpeg_raises() {
    if !tools_available() {
        eprintln!("skip: ffmpeg/ffprobe not available");
        return;
    }
    let work = temp_dir("explicit");
    let video = work.join("clip.mp4");
    make_video(&video, 1.0);
    let options = ThumbnailOptions {
        ffmpeg_path: Some(work.join("no-ffmpeg.exe")),
        ..Default::default()
    };
    let result = make_video_thumbnail(&video, Some(&options));
    assert!(matches!(result, Err(Error::Thumbnail(_))));
    let _ = fs::remove_dir_all(&work);
}
