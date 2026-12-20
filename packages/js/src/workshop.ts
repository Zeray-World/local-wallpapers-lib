/** Wallpaper Engine 创意工坊辅助：唤起官方页面、等待本地下载完成。 */
import { spawn } from "node:child_process";
import * as path from "node:path";
import { ensureWallpaperOptions, resolveWorkshopDirs } from "./core.js";
import { WallpaperError, WorkshopTimeoutError } from "./errors.js";
import { errorMessage, isFile } from "./fsutil.js";
import type { WaitForWorkshopOptions } from "./types.js";

function validateItemId(itemId: string): void {
  if (typeof itemId !== "string" || !/^[0-9]+$/.test(itemId)) {
    throw new WallpaperError(
      `item_id must be a string of ASCII digits, got ${JSON.stringify(itemId)}`,
    );
  }
}

/** 返回工坊条目的 Steam 官方页面链接。 */
export function workshopUrl(itemId: string): string {
  validateItemId(itemId);
  return `steam://url/CommunityFilePage/${itemId}`;
}

/** 用系统默认方式打开工坊页面，不登录、不下载。 */
export function openWorkshopItem(itemId: string): void {
  const url = workshopUrl(itemId);
  try {
    let child;
    if (process.platform === "win32") {
      child = spawn("cmd", ["/c", "start", "", url], {
        detached: true,
        stdio: "ignore",
        windowsHide: true,
      });
    } else if (process.platform === "darwin") {
      child = spawn("open", [url], { detached: true, stdio: "ignore" });
    } else {
      child = spawn("xdg-open", [url], { detached: true, stdio: "ignore" });
    }
    child.on("error", () => {
      // 子进程启动失败不影响调用方，由等待接口负责判断下载是否完成
    });
    child.unref();
  } catch (error) {
    throw new WallpaperError(`failed to open workshop page: ${errorMessage(error)}`);
  }
}

/** 轮询本地工坊目录，出现 project.json 后返回条目目录的绝对路径。 */
export async function waitForWorkshopItem(
  itemId: string,
  options: WaitForWorkshopOptions = {},
): Promise<string> {
  validateItemId(itemId);
  if (options === null || typeof options !== "object" || Array.isArray(options)) {
    throw new WallpaperError(
      `options must be an object, got ${options === null ? "null" : typeof options}`,
    );
  }
  const timeout = options.timeoutSeconds ?? 300;
  const interval = options.intervalSeconds ?? 1;
  // NaN / 非数字会让 deadline 失效并陷入死循环，这里显式报错
  if (typeof timeout !== "number" || Number.isNaN(timeout)) {
    throw new WallpaperError(`timeoutSeconds must be a finite number, got ${String(options.timeoutSeconds)}`);
  }
  if (typeof interval !== "number" || Number.isNaN(interval)) {
    throw new WallpaperError(`intervalSeconds must be a finite number, got ${String(options.intervalSeconds)}`);
  }
  ensureWallpaperOptions(options.options);
  const dirs = resolveWorkshopDirs(options.options ?? {});
  if (dirs.length === 0) {
    throw new WallpaperError(
      "no Wallpaper Engine workshop directory found; is Steam / Wallpaper Engine installed?",
    );
  }
  const deadline = Date.now() + Math.max(timeout, 0) * 1000;
  for (;;) {
    for (const workshopDir of dirs) {
      const itemDir = path.join(workshopDir, itemId);
      if (isFile(path.join(itemDir, "project.json"))) {
        return path.resolve(itemDir);
      }
    }
    const remaining = deadline - Date.now();
    if (remaining <= 0) {
      throw new WorkshopTimeoutError(
        `workshop item ${itemId} did not appear within ${timeout} seconds`,
      );
    }
    const wait = Math.min(Math.max(interval, 0.01) * 1000, remaining);
    await new Promise((resolve) => setTimeout(resolve, wait));
  }
}
