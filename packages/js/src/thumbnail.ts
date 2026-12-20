/** 视频缩略图：调用系统 ffmpeg / ffprobe 生成单张 JPG。 */
import { spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { ThumbnailError, WallpaperError } from "./errors.js";
import { isFile } from "./fsutil.js";
import type { ThumbnailOptions } from "./types.js";

const PROCESS_TIMEOUT = 120000;

function findInPath(name: string): string | undefined {
  const directories = (process.env.PATH ?? "").split(path.delimiter).filter(Boolean);
  const suffixes = process.platform === "win32" ? [".exe", ""] : [""];
  for (const directory of directories) {
    for (const suffix of suffixes) {
      const candidate = path.join(directory, name + suffix);
      if (isFile(candidate)) {
        return candidate;
      }
    }
  }
  return undefined;
}

function findTool(explicit: string | undefined, name: string, optionName: string): string {
  if (explicit !== undefined && explicit !== "") {
    if (isFile(explicit)) {
      return explicit;
    }
    throw new ThumbnailError(`${name} not found: ${explicit}`);
  }
  const found = findInPath(name);
  if (found === undefined) {
    throw new ThumbnailError(
      `${name} not found in PATH; install ffmpeg or set ${optionName} explicitly`,
    );
  }
  return found;
}

function probeDuration(ffprobe: string, video: string): number {
  const result = spawnSync(
    ffprobe,
    [
      "-v",
      "error",
      "-show_entries",
      "format=duration",
      "-of",
      "default=noprint_wrappers=1:nokey=1",
      video,
    ],
    { encoding: "utf8", timeout: PROCESS_TIMEOUT, windowsHide: true },
  );
  if (result.error) {
    throw new ThumbnailError(`failed to run ffprobe: ${result.error.message}`);
  }
  if (result.status !== 0) {
    const detail = (result.stderr ?? "").trim() || "unknown error";
    throw new ThumbnailError(`ffprobe failed for ${video}: ${detail}`);
  }
  const lines = (result.stdout ?? "")
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  const duration = lines.length > 0 ? Number(lines[0]) : Number.NaN;
  if (!Number.isFinite(duration) || duration <= 0) {
    throw new ThumbnailError(`could not read a valid duration from ${video}`);
  }
  return duration;
}

function capture(ffmpeg: string, video: string, output: string, timestamp: number): void {
  const result = spawnSync(
    ffmpeg,
    [
      "-nostdin",
      "-hide_banner",
      "-loglevel",
      "error",
      "-y",
      "-ss",
      timestamp.toFixed(3),
      "-i",
      video,
      "-frames:v",
      "1",
      "-q:v",
      "2",
      output,
    ],
    { encoding: "utf8", timeout: PROCESS_TIMEOUT, windowsHide: true },
  );
  if (result.error) {
    throw new ThumbnailError(`failed to run ffmpeg: ${result.error.message}`);
  }
  if (result.status !== 0) {
    const detail = (result.stderr ?? "").trim() || "unknown error";
    throw new ThumbnailError(`ffmpeg failed for ${video}: ${detail}`);
  }
  let size = 0;
  try {
    size = fs.statSync(output).size;
  } catch {
    size = 0;
  }
  if (!fs.existsSync(output) || size === 0) {
    throw new ThumbnailError(`ffmpeg produced no thumbnail for ${video}`);
  }
}

/** 为视频生成 JPG 缩略图并返回其绝对路径。 */
export function makeVideoThumbnail(videoPath: string, options: ThumbnailOptions = {}): string {
  if (typeof videoPath !== "string" || videoPath.trim() === "") {
    throw new WallpaperError(
      `videoPath must be a non-empty path string, got ${videoPath === null ? "null" : typeof videoPath}`,
    );
  }
  if (options === null || typeof options !== "object" || Array.isArray(options)) {
    throw new WallpaperError(
      `options must be an object, got ${options === null ? "null" : typeof options}`,
    );
  }
  for (const key of ["outputPath", "ffmpegPath", "ffprobePath"] as const) {
    const value = options[key];
    if (value !== undefined && value !== null && typeof value !== "string") {
      throw new WallpaperError(`${key} must be a string path`);
    }
  }
  const video = path.resolve(videoPath);
  if (!isFile(video)) {
    throw new ThumbnailError(`video not found: ${video}`);
  }
  const ffmpeg = findTool(options.ffmpegPath, "ffmpeg", "ffmpegPath");
  const ffprobe = findTool(options.ffprobePath, "ffprobe", "ffprobePath");

  let output: string;
  if (options.outputPath) {
    output = path.resolve(options.outputPath);
  } else {
    const videoStem = path.basename(video, path.extname(video));
    output = path.join(path.dirname(video), `${videoStem}.thumbnail.jpg`);
  }
  if (fs.existsSync(output) && !options.overwrite) {
    throw new ThumbnailError(`output already exists: ${output} (set overwrite=true to replace it)`);
  }
  fs.mkdirSync(path.dirname(output), { recursive: true });

  const duration = probeDuration(ffprobe, video);
  const timestamp = duration < 1 ? 0 : Math.min(duration * 0.1, 5);
  try {
    try {
      capture(ffmpeg, video, output, timestamp);
    } catch (error) {
      if (timestamp <= 0) {
        throw error;
      }
      capture(ffmpeg, video, output, 0);
    }
  } catch (error) {
    try {
      if (fs.existsSync(output)) {
        fs.unlinkSync(output);
      }
    } catch {
      // 忽略清理失败
    }
    throw error;
  }
  return output;
}
