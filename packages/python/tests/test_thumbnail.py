"""视频缩略图测试（需要本机可用的 ffmpeg / ffprobe）。"""
from __future__ import annotations

import shutil
import subprocess
from pathlib import Path

import pytest

from local_wallpapers import (
    ThumbnailError,
    ThumbnailOptions,
    WallpaperError,
    make_video_thumbnail,
)

FFMPEG = shutil.which("ffmpeg")
FFPROBE = shutil.which("ffprobe")
requires_ffmpeg = pytest.mark.skipif(
    not (FFMPEG and FFPROBE), reason="本机缺少 ffmpeg/ffprobe，跳过缩略图测试"
)


def make_video(path: Path, duration: float) -> Path:
    subprocess.run(
        [
            FFMPEG,
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "lavfi",
            "-i",
            f"testsrc=duration={duration}:size=160x120:rate=10",
            "-pix_fmt",
            "yuv420p",
            str(path),
        ],
        check=True,
    )
    return path


@requires_ffmpeg
def test_default_output_and_overwrite(tmp_path):
    video = make_video(tmp_path / "clip.mp4", 2.0)
    thumbnail = make_video_thumbnail(str(video))
    assert Path(thumbnail) == tmp_path / "clip.thumbnail.jpg"
    assert Path(thumbnail).read_bytes()[:3] == b"\xff\xd8\xff"

    with pytest.raises(ThumbnailError):
        make_video_thumbnail(str(video))

    again = make_video_thumbnail(str(video), ThumbnailOptions(overwrite=True))
    assert again == thumbnail


@requires_ffmpeg
def test_custom_output_path_creates_parents(tmp_path):
    video = make_video(tmp_path / "clip.mp4", 2.0)
    output = tmp_path / "nested" / "dir" / "thumb.jpg"
    result = make_video_thumbnail(str(video), ThumbnailOptions(output_path=str(output)))
    assert Path(result) == output
    assert output.is_file()


@requires_ffmpeg
def test_short_video_falls_back_to_start(tmp_path):
    video = make_video(tmp_path / "short.mp4", 0.5)
    thumbnail = make_video_thumbnail(str(video))
    assert Path(thumbnail).is_file()


def test_missing_video_raises(tmp_path):
    with pytest.raises(ThumbnailError):
        make_video_thumbnail(str(tmp_path / "missing.mp4"))


@requires_ffmpeg
def test_corrupt_video_raises(tmp_path):
    broken = tmp_path / "broken.mp4"
    broken.write_bytes(b"definitely not a video")
    with pytest.raises(ThumbnailError):
        make_video_thumbnail(str(broken))


@requires_ffmpeg
@requires_ffmpeg
def test_ffprobe_fallback_uses_ffmpeg(tmp_path):
    video = make_video(tmp_path / "clip.mp4", 2.0)
    broken_ffprobe = tmp_path / "fake-ffprobe.exe"
    broken_ffprobe.write_bytes(b"not an executable")
    thumbnail = make_video_thumbnail(
        str(video), ThumbnailOptions(ffprobe_path=str(broken_ffprobe))
    )
    assert Path(thumbnail).is_file()


def test_invalid_video_path_raises():
    with pytest.raises(WallpaperError):
        make_video_thumbnail(None)  # type: ignore[arg-type]
    with pytest.raises(WallpaperError):
        make_video_thumbnail("")


@requires_ffmpeg
def test_missing_explicit_ffmpeg_raises(tmp_path):
    video = make_video(tmp_path / "clip.mp4", 1.0)
    with pytest.raises(ThumbnailError):
        make_video_thumbnail(
            str(video), ThumbnailOptions(ffmpeg_path=str(tmp_path / "no-ffmpeg.exe"))
        )
