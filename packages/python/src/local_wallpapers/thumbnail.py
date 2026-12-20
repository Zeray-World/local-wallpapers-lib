"""视频缩略图：调用系统 ffmpeg / ffprobe 生成单张 JPG。"""
from __future__ import annotations

import os
import re
import shutil
import subprocess
from typing import Optional

from .core import _require_options, _require_path
from .errors import ThumbnailError
from .options import ThumbnailOptions

_PROCESS_TIMEOUT = 120
_FFMPEG_DURATION_RE = re.compile(r"Duration:\s*(\d+):(\d+):(\d+(?:\.\d+)?)")


def _find_tool(explicit: Optional[str], name: str, required: bool = True) -> Optional[str]:
    if explicit:
        if os.path.isfile(explicit):
            return explicit
        raise ThumbnailError(f"{name} not found: {explicit}")
    found = shutil.which(name)
    if not found and required:
        raise ThumbnailError(
            f"{name} not found in PATH; install ffmpeg or set {name}_path explicitly"
        )
    return found


def _run(command, what: str):
    try:
        return subprocess.run(
            command,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=_PROCESS_TIMEOUT,
        )
    except (OSError, subprocess.SubprocessError) as exc:
        raise ThumbnailError(f"failed to run {what}: {exc}") from exc


def _duration_from_ffprobe(ffprobe: str, video: str) -> float:
    proc = _run(
        [
            ffprobe,
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            video,
        ],
        "ffprobe",
    )
    if proc.returncode != 0:
        detail = proc.stderr.strip() or "unknown error"
        raise ThumbnailError(f"ffprobe failed for {video}: {detail}")
    lines = [line.strip() for line in proc.stdout.splitlines() if line.strip()]
    try:
        duration = float(lines[0])
    except (IndexError, ValueError) as exc:
        raise ThumbnailError(f"could not read duration of {video}") from exc
    if not duration > 0:
        raise ThumbnailError(f"invalid video duration for {video}: {duration}")
    return duration


def _duration_from_ffmpeg(ffmpeg: str, video: str) -> float:
    """ffprobe 不可用或失败时，从 `ffmpeg -i` 的 stderr 里解析时长。"""
    proc = _run([ffmpeg, "-nostdin", "-hide_banner", "-i", video], "ffmpeg")
    match = _FFMPEG_DURATION_RE.search(proc.stderr or "")
    if not match:
        lines = [line.strip() for line in (proc.stderr or "").splitlines() if line.strip()]
        detail = lines[-1] if lines else "unknown error"
        raise ThumbnailError(f"could not read a valid duration from {video}: {detail}")
    hours, minutes, seconds = (float(part) for part in match.groups())
    duration = hours * 3600 + minutes * 60 + seconds
    if not duration > 0:
        raise ThumbnailError(f"invalid video duration for {video}: {duration}")
    return duration


def _probe_duration(ffprobe: Optional[str], ffmpeg: str, video: str) -> float:
    if ffprobe is not None:
        try:
            return _duration_from_ffprobe(ffprobe, video)
        except ThumbnailError:
            pass  # ffprobe 不可用或解析失败时回退到 ffmpeg 自带信息
    return _duration_from_ffmpeg(ffmpeg, video)


def _capture(ffmpeg: str, video: str, output: str, timestamp: float) -> None:
    proc = _run(
        [
            ffmpeg,
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-ss",
            f"{timestamp:.3f}",
            "-i",
            video,
            "-frames:v",
            "1",
            "-q:v",
            "2",
            output,
        ],
        "ffmpeg",
    )
    if proc.returncode != 0:
        detail = proc.stderr.strip() or "unknown error"
        raise ThumbnailError(f"ffmpeg failed for {video}: {detail}")
    if not os.path.isfile(output) or os.path.getsize(output) == 0:
        raise ThumbnailError(f"ffmpeg produced no thumbnail for {video}")
    with open(output, "rb") as fh:
        if fh.read(3) != b"\xff\xd8\xff":
            raise ThumbnailError(f"ffmpeg output is not a valid JPEG for {video}")


def make_video_thumbnail(video_path: str, options: Optional[ThumbnailOptions] = None) -> str:
    """为视频生成 JPG 缩略图并返回其绝对路径。"""
    _require_options(options, ThumbnailOptions)
    opts = options or ThumbnailOptions()
    video = os.path.abspath(_require_path(video_path, "video_path"))
    if not os.path.isfile(video):
        raise ThumbnailError(f"video not found: {video}")

    ffmpeg = _find_tool(opts.ffmpeg_path, "ffmpeg")
    # ffprobe 是可选的：没有时回退到 ffmpeg 解析时长
    ffprobe = _find_tool(opts.ffprobe_path, "ffprobe", required=False)

    if opts.output_path:
        output = os.path.abspath(opts.output_path)
    else:
        stem = os.path.splitext(os.path.basename(video))[0]
        output = os.path.join(os.path.dirname(video), f"{stem}.thumbnail.jpg")

    if os.path.exists(output) and not opts.overwrite:
        raise ThumbnailError(
            f"output already exists: {output} (set overwrite=true to replace it)"
        )
    os.makedirs(os.path.dirname(output), exist_ok=True)

    duration = _probe_duration(ffprobe, ffmpeg, video)
    timestamp = 0.0 if duration < 1.0 else min(duration * 0.1, 5.0)
    try:
        try:
            _capture(ffmpeg, video, output, timestamp)
        except ThumbnailError:
            if timestamp <= 0:
                raise
            _capture(ffmpeg, video, output, 0.0)
    except ThumbnailError:
        if os.path.exists(output):
            try:
                os.remove(output)
            except OSError:
                pass
        raise
    return output
