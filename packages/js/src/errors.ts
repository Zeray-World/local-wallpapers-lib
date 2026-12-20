/** local-wallpapers 的错误类型。 */

export class WallpaperError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "WallpaperError";
  }
}

export class UnsupportedPlatformError extends WallpaperError {
  constructor(message: string) {
    super(message);
    this.name = "UnsupportedPlatformError";
  }
}

export class ThumbnailError extends WallpaperError {
  constructor(message: string) {
    super(message);
    this.name = "ThumbnailError";
  }
}

export class WorkshopTimeoutError extends WallpaperError {
  constructor(message: string) {
    super(message);
    this.name = "WorkshopTimeoutError";
  }
}
