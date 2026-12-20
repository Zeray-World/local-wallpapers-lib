const test = require("node:test");
const assert = require("node:assert/strict");

const pkg = require("../dist/cjs/index.js");

test("CommonJS require exposes the same API", () => {
  assert.equal(pkg.version, "0.1.2");
  for (const name of [
    "getWallpapers",
    "reverseWallpapers",
    "filterWallpapers",
    "exportWallpapers",
    "makeVideoThumbnail",
    "openWorkshopItem",
    "waitForWorkshopItem",
    "workshopUrl",
    "local_wallpaper_Developer",
    "WallpaperError",
    "UnsupportedPlatformError",
    "ThumbnailError",
    "WorkshopTimeoutError",
  ]) {
    assert.equal(typeof pkg[name], "function", name);
  }
  assert.deepEqual(pkg.reverseWallpapers({ b: "p1", a: "p1", c: "p2" }), { p1: "a", p2: "c" });
  assert.deepEqual(pkg.filterWallpapers({ a: "x/y.mp4", b: "x/z.jpg" }, { extensions: "mp4" }), {
    a: "x/y.mp4",
  });
});
