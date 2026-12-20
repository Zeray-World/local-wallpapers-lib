// 演示 local-wallpapers 的核心 API（先执行 npm run build）。
import {
  filterWallpapers,
  getWallpapers,
  local_wallpaper_Developer,
  reverseWallpapers,
} from "../dist/esm/index.js";

const wallpapers = getWallpapers();
console.log(`共找到 ${Object.keys(wallpapers).length} 张壁纸：`);
for (const [name, file] of Object.entries(wallpapers)) {
  console.log(`${name} -> ${file}`);
}
console.log("反向字典条目数:", Object.keys(reverseWallpapers(wallpapers)).length);
console.log("其中 mp4 视频壁纸:", Object.keys(filterWallpapers(wallpapers, { extensions: "mp4" })).length);
local_wallpaper_Developer();
