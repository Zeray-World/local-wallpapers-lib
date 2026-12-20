import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";

import { ThumbnailError, WallpaperError, makeVideoThumbnail } from "../dist/esm/index.js";

function findInPath(name) {
  const suffixes = process.platform === "win32" ? [".exe", ""] : [""];
  for (const dir of (process.env.PATH ?? "").split(path.delimiter).filter(Boolean)) {
    for (const suffix of suffixes) {
      const candidate = path.join(dir, name + suffix);
      if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) {
        return candidate;
      }
    }
  }
  return undefined;
}

const FFMPEG = findInPath("ffmpeg");
const FFPROBE = findInPath("ffprobe");
const skip = !(FFMPEG && FFPROBE) ? "本机缺少 ffmpeg/ffprobe，跳过缩略图测试" : false;

function tempDir() {
  return fs.mkdtempSync(path.join(os.tmpdir(), "local-wallpapers-js-"));
}

function makeVideo(file, duration) {
  const result = spawnSync(
    FFMPEG,
    [
      "-nostdin",
      "-hide_banner",
      "-loglevel",
      "error",
      "-y",
      "-f",
      "lavfi",
      "-i",
      `testsrc=duration=${duration}:size=160x120:rate=10`,
      "-pix_fmt",
      "yuv420p",
      file,
    ],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stderr);
  return file;
}

test("default output and overwrite", { skip }, () => {
  const work = tempDir();
  const video = makeVideo(path.join(work, "clip.mp4"), 2.0);
  const thumbnail = makeVideoThumbnail(video);
  assert.equal(thumbnail, path.join(work, "clip.thumbnail.jpg"));
  assert.deepEqual(fs.readFileSync(thumbnail).subarray(0, 3), Buffer.from([0xff, 0xd8, 0xff]));

  assert.throws(() => makeVideoThumbnail(video), ThumbnailError);
  assert.equal(makeVideoThumbnail(video, { overwrite: true }), thumbnail);
});

test("custom output path creates parents", { skip }, () => {
  const work = tempDir();
  const video = makeVideo(path.join(work, "clip.mp4"), 2.0);
  const output = path.join(work, "nested", "dir", "thumb.jpg");
  const result = makeVideoThumbnail(video, { outputPath: output });
  assert.equal(result, output);
  assert.equal(fs.existsSync(output), true);
});

test("falls back to ffmpeg when ffprobe is broken", { skip }, () => {
  const work = tempDir();
  const video = makeVideo(path.join(work, "clip.mp4"), 2.0);
  const fakeProbe = path.join(work, "fake-ffprobe.exe");
  fs.writeFileSync(fakeProbe, "not an executable");
  const thumbnail = makeVideoThumbnail(video, { ffprobePath: fakeProbe });
  assert.equal(fs.existsSync(thumbnail), true);
});

test("short video falls back to start", { skip }, () => {
  const work = tempDir();
  const video = makeVideo(path.join(work, "short.mp4"), 0.5);
  assert.equal(fs.existsSync(makeVideoThumbnail(video)), true);
});

test("missing video raises", () => {
  assert.throws(() => makeVideoThumbnail(path.join(tempDir(), "missing.mp4")), ThumbnailError);
});

test("invalid video path raises WallpaperError", () => {
  assert.throws(() => makeVideoThumbnail(null), WallpaperError);
  assert.throws(() => makeVideoThumbnail(""), WallpaperError);
});

test("corrupt video raises", { skip }, () => {
  const work = tempDir();
  const broken = path.join(work, "broken.mp4");
  fs.writeFileSync(broken, "definitely not a video");
  assert.throws(() => makeVideoThumbnail(broken), ThumbnailError);
});

test("missing explicit ffmpeg raises", { skip }, () => {
  const work = tempDir();
  const video = makeVideo(path.join(work, "clip.mp4"), 1.0);
  assert.throws(
    () => makeVideoThumbnail(video, { ffmpegPath: path.join(work, "no-ffmpeg.exe") }),
    ThumbnailError,
  );
});
