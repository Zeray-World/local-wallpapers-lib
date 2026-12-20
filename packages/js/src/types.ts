/** 公开类型定义。 */

export type WallpaperSource = "desktop" | "system" | "spotlight" | "workshop" | "extra";

export type ExportMode = "copy" | "hardlink";

export interface WallpaperOptions {
  includeDesktop?: boolean;
  includeSystem?: boolean;
  includeSpotlight?: boolean;
  includeWorkshop?: boolean;
  extraDirs?: string[];
  desktopWallpaper?: string;
  systemDir?: string;
  spotlightDir?: string;
  workshopDirs?: string[];
}

export interface FilterOptions {
  keyword?: string;
  source?: WallpaperSource;
  extensions?: string[] | string;
  options?: WallpaperOptions;
}

export interface ExportOptions {
  targetDir: string;
  mode?: ExportMode;
}

export interface ThumbnailOptions {
  outputPath?: string;
  overwrite?: boolean;
  ffmpegPath?: string;
  ffprobePath?: string;
}

export interface WaitForWorkshopOptions {
  timeoutSeconds?: number;
  intervalSeconds?: number;
  options?: WallpaperOptions;
}
