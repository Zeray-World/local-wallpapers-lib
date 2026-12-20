import test from "node:test";
import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import {
  WallpaperError,
  exportWallpapers,
  filterWallpapers,
  getWallpapers,
  local_wallpaper_Developer,
  reverseWallpapers,
} from "../dist/esm/index.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const FIXTURES = path.resolve(here, "../../../shared/fixtures");
const windowsOnly = process.platform === "win32" ? test : test.skip;

function fixtureOptions(overrides = {}) {
  return {
    desktopWallpaper: path.join(FIXTURES, "root", "desktop", "current.jpg"),
    systemDir: path.join(FIXTURES, "root", "system"),
    spotlightDir: path.join(FIXTURES, "root", "spotlight", "Assets"),
    workshopDirs: [path.join(FIXTURES, "root", "workshop", "431960")],
    extraDirs: [path.join(FIXTURES, "root", "extra")],
    ...overrides,
  };
}

function expectedMap() {
  const data = JSON.parse(fs.readFileSync(path.join(FIXTURES, "expected.json"), "utf8"));
  return Object.fromEntries(
    Object.entries(data).map(([name, rel]) => [name, path.join(FIXTURES, ...rel.split("/"))]),
  );
}

function tempDir() {
  return fs.mkdtempSync(path.join(os.tmpdir(), "local-wallpapers-js-"));
}

windowsOnly("fixture scan matches expected", () => {
  const result = getWallpapers(fixtureOptions());
  assert.deepEqual(result, expectedMap());
  assert.deepEqual(Object.keys(result), Object.keys(result).sort());
});

windowsOnly("same path is collected once", () => {
  const desktop = path.join(FIXTURES, "root", "system", "Windows", "img0.jpg");
  const result = getWallpapers(fixtureOptions({ desktopWallpaper: desktop }));
  assert.equal(result["img0"], path.resolve(desktop));
  assert.equal(result["img0 (Themes)"], path.join(FIXTURES, "root", "system", "Themes", "img0.jpg"));
  assert.equal("img0 (Windows)" in result, false);
  assert.equal(Object.keys(result).length, Object.keys(expectedMap()).length - 1);
});

windowsOnly("sources can be disabled", () => {
  const onlyExtra = getWallpapers(
    fixtureOptions({
      includeDesktop: false,
      includeSystem: false,
      includeSpotlight: false,
      includeWorkshop: false,
    }),
  );
  assert.deepEqual(Object.keys(onlyExtra), ["city", "mountain"]);

  const empty = getWallpapers(
    fixtureOptions({
      includeDesktop: false,
      includeSystem: false,
      includeSpotlight: false,
      includeWorkshop: false,
      extraDirs: [],
    }),
  );
  assert.deepEqual(empty, {});
});

windowsOnly("missing directories are ignored", () => {
  const missing = path.join(tempDir(), "missing");
  const result = getWallpapers({
    desktopWallpaper: path.join(missing, "a.jpg"),
    systemDir: path.join(missing, "system"),
    spotlightDir: path.join(missing, "spotlight"),
    workshopDirs: [path.join(missing, "workshop")],
    extraDirs: [path.join(missing, "extra")],
  });
  assert.deepEqual(result, {});
});

test("reverseWallpapers", () => {
  const wallpapers = expectedMap();
  const reversed = reverseWallpapers(wallpapers);
  assert.deepEqual(Object.keys(reversed), Object.values(wallpapers).sort());
  for (const [name, file] of Object.entries(wallpapers)) {
    assert.equal(reversed[file], name);
  }
  assert.deepEqual(reverseWallpapers({ b: "p1", a: "p1", c: "p2" }), { p1: "a", p2: "c" });
});

test("filterWallpapers", () => {
  const wallpapers = expectedMap();
  const options = fixtureOptions();
  const keys = (result) => Object.keys(result);

  assert.deepEqual(keys(filterWallpapers(wallpapers, { keyword: "img0", options })), [
    "img0",
    "img0 (2000000001)",
    "img0 (Windows)",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { keyword: "IMG0", options })), [
    "img0",
    "img0 (2000000001)",
    "img0 (Windows)",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { source: "desktop", options })), ["current"]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { source: "system", options })), [
    "forest",
    "forest (Nature)",
    "img0",
    "img0 (Windows)",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { source: "spotlight", options })), [
    "0f9e8d7c6b5a4938271605f4e3d2c1b0",
    "a1b2c3d4e5f60718293a4b5c6d7e8f90",
    "ffffffffffffffffffffffffffffffff",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { source: "workshop", options })), [
    "img0 (2000000001)",
    "index",
    "四季夏目",
    "四季夏目 (2000000004)",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { source: "extra", options })), [
    "city",
    "mountain",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { extensions: "mp4" })), [
    "四季夏目",
    "四季夏目 (2000000004)",
  ]);
  assert.deepEqual(keys(filterWallpapers(wallpapers, { extensions: [".JPG"] })), [
    "current",
    "forest",
    "img0",
    "img0 (2000000001)",
    "img0 (Windows)",
    "index",
    "mountain",
  ]);
  assert.deepEqual(
    keys(
      filterWallpapers(wallpapers, {
        keyword: "夏目",
        source: "workshop",
        extensions: ["mp4"],
        options,
      }),
    ),
    ["四季夏目", "四季夏目 (2000000004)"],
  );
  assert.deepEqual(filterWallpapers(wallpapers), wallpapers);
  assert.deepEqual(filterWallpapers(wallpapers, { keyword: "不存在的关键词" }), {});
  assert.throws(() => filterWallpapers(wallpapers, { source: "nowhere", options }), WallpaperError);
});

test("exportWallpapers copies and skips existing files", () => {
  const wallpapers = expectedMap();
  const target = path.join(tempDir(), "out");
  const picked = { current: wallpapers.current, img0: wallpapers.img0 };

  const exported = exportWallpapers(picked, { targetDir: target, mode: "copy" });
  assert.deepEqual(Object.keys(exported), ["current", "img0"]);
  assert.deepEqual(
    fs.readFileSync(exported.current),
    fs.readFileSync(picked.current),
  );

  fs.writeFileSync(exported.current, "old");
  const again = exportWallpapers(picked, { targetDir: target, mode: "copy" });
  assert.deepEqual(again, {});
  assert.equal(fs.readFileSync(exported.current, "utf8"), "old");
});

test("exportWallpapers renames collisions", () => {
  const sourceA = path.join(FIXTURES, "root", "system", "Themes", "img0.jpg");
  const sourceB = path.join(FIXTURES, "root", "system", "Windows", "img0.jpg");
  const exported = exportWallpapers({ a: sourceA, b: sourceB }, { targetDir: tempDir() });
  assert.equal(path.basename(exported.a), "img0.jpg");
  assert.equal(path.basename(exported.b), "img0_2.jpg");
  assert.equal(fs.existsSync(exported.b), true);
});

test("exportWallpapers hardlink on same volume and fallback on other volume", () => {
  const work = tempDir();
  const source = path.join(work, "src", "current.jpg");
  fs.mkdirSync(path.dirname(source), { recursive: true });
  fs.copyFileSync(expectedMap().current, source);
  const exported = exportWallpapers({ current: source }, { targetDir: path.join(work, "out"), mode: "hardlink" });
  assert.equal(fs.statSync(source).ino, fs.statSync(exported.current).ino);

  const fallback = exportWallpapers(
    { current: expectedMap().current },
    { targetDir: path.join(tempDir(), "out"), mode: "hardlink" },
  );
  assert.deepEqual(fs.readFileSync(fallback.current), fs.readFileSync(expectedMap().current));
});

test("exportWallpapers errors", () => {
  const wallpapers = expectedMap();
  const target = tempDir();
  assert.throws(() => exportWallpapers(wallpapers, { targetDir: target, mode: "teleport" }), WallpaperError);
  assert.throws(
    () => exportWallpapers({ ghost: path.join(target, "ghost.jpg") }, { targetDir: target }),
    WallpaperError,
  );
});

test("invalid arguments raise WallpaperError", () => {
  const wallpapers = expectedMap();
  assert.throws(() => reverseWallpapers(null), WallpaperError);
  assert.throws(() => filterWallpapers(null), WallpaperError);
  assert.throws(() => filterWallpapers(wallpapers, null), WallpaperError);
  assert.throws(() => filterWallpapers(wallpapers, { keyword: 123 }), WallpaperError);
  assert.throws(() => filterWallpapers(wallpapers, { extensions: 123 }), WallpaperError);
  assert.throws(() => exportWallpapers(wallpapers, undefined), WallpaperError);
  assert.throws(() => exportWallpapers(wallpapers, { targetDir: "" }), WallpaperError);
  assert.throws(() => getWallpapers(null), WallpaperError);
});

test("easter egg prints and returns the developer text", () => {
  const lines = [];
  const original = console.log;
  console.log = (...args) => lines.push(args.join(" "));
  try {
    const returned = local_wallpaper_Developer();
    assert.equal(returned, "作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib");
  } finally {
    console.log = original;
  }
  assert.deepEqual(lines, ["作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib"]);
});
