/** local-wallpapers：扫描本机已有壁纸，返回 {壁纸名: 绝对路径} 字典。 */
export {
  IMAGE_EXTENSIONS,
  SOURCES,
  exportWallpapers,
  filterWallpapers,
  getWallpapers,
  reverseWallpapers,
} from "./core.js";
export { DEVELOPER_TEXT, local_wallpaper_Developer } from "./easter.js";
export {
  ThumbnailError,
  UnsupportedPlatformError,
  WallpaperError,
  WorkshopTimeoutError,
} from "./errors.js";
export { makeVideoThumbnail } from "./thumbnail.js";
export type {
  ExportMode,
  ExportOptions,
  FilterOptions,
  ThumbnailOptions,
  WaitForWorkshopOptions,
  WallpaperOptions,
  WallpaperSource,
} from "./types.js";
export { openWorkshopItem, waitForWorkshopItem, workshopUrl } from "./workshop.js";

export const version = "0.1.2";
