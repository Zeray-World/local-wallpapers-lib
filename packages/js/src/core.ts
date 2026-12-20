/** 核心实现：壁纸扫描、反向、筛选与导出。 */
import * as fs from "node:fs";
import * as path from "node:path";
import { UnsupportedPlatformError, WallpaperError } from "./errors.js";
import { compareStrings, errorMessage, isDir, isFile } from "./fsutil.js";
import * as platform from "./platform.js";
import type { ExportOptions, FilterOptions, WallpaperOptions, WallpaperSource } from "./types.js";

const WORKSHOP_APP_ID = "431960";
export const IMAGE_EXTENSIONS = new Set([
  ".jpg",
  ".jpeg",
  ".png",
  ".bmp",
  ".gif",
  ".webp",
  ".tif",
  ".tiff",
]);
export const SOURCES: WallpaperSource[] = ["desktop", "system", "spotlight", "workshop", "extra"];

export interface ResolvedDirs {
  desktop?: string;
  system?: string;
  spotlight?: string;
  workshop: string[];
}

function describeValue(value: unknown): string {
  if (value === null) {
    return "null";
  }
  if (Array.isArray(value)) {
    return "array";
  }
  return typeof value;
}

/** 校验 {名: 路径} 映射，避免 null / 错误类型抛出难以理解的原始异常。 */
function ensureWallpapers(wallpapers: unknown, label = "wallpapers"): asserts wallpapers is Record<string, string> {
  if (wallpapers === null || typeof wallpapers !== "object" || Array.isArray(wallpapers)) {
    throw new WallpaperError(`${label} must be an object of {name: path}, got ${describeValue(wallpapers)}`);
  }
  for (const [name, file] of Object.entries(wallpapers as Record<string, unknown>)) {
    if (typeof file !== "string") {
      throw new WallpaperError(
        `${label} values must be strings, got ${describeValue(file)} for ${JSON.stringify(name)}`,
      );
    }
  }
}

/** 校验可选配置对象；undefined 表示使用默认值。 */
export function ensureWallpaperOptions(options: unknown): void {
  if (options === undefined) {
    return;
  }
  if (options === null || typeof options !== "object" || Array.isArray(options)) {
    throw new WallpaperError(`options must be an object, got ${describeValue(options)}`);
  }
  const record = options as Record<string, unknown>;
  for (const key of ["extraDirs", "workshopDirs"]) {
    const value = record[key];
    if (value !== undefined && (!Array.isArray(value) || value.some((item) => typeof item !== "string"))) {
      throw new WallpaperError(`${key} must be an array of directory paths`);
    }
  }
  for (const key of ["desktopWallpaper", "systemDir", "spotlightDir"]) {
    const value = record[key];
    if (value !== undefined && value !== null && typeof value !== "string") {
      throw new WallpaperError(`${key} must be a string path`);
    }
  }
}

function ensureNonEmptyPath(value: unknown, label: string): string {
  if (typeof value !== "string" || value.trim() === "") {
    throw new WallpaperError(`${label} must be a non-empty path string, got ${describeValue(value)}`);
  }
  return value;
}

function existingFile(value?: string): string | undefined {
  if (!value) {
    return undefined;
  }
  const resolved = path.resolve(value);
  return isFile(resolved) ? resolved : undefined;
}

function existingDir(value?: string): string | undefined {
  if (!value) {
    return undefined;
  }
  const resolved = path.resolve(value);
  return isDir(resolved) ? resolved : undefined;
}

/** 路径比较键：Windows 上大小写不敏感。 */
function pathKey(target: string): string {
  const resolved = path.resolve(target);
  return process.platform === "win32" ? resolved.toLowerCase() : resolved;
}

function uniqueDirs(values: string[]): string[] {
  const result: string[] = [];
  const seen = new Set<string>();
  for (const value of values) {
    const resolved = existingDir(value);
    if (resolved === undefined) {
      continue;
    }
    const marker = pathKey(resolved);
    if (seen.has(marker)) {
      continue;
    }
    seen.add(marker);
    result.push(resolved);
  }
  return result;
}

/** 只解析工坊目录，避免无关的注册表查询。 */
export function resolveWorkshopDirs(options: WallpaperOptions = {}): string[] {
  return options.workshopDirs && options.workshopDirs.length > 0
    ? uniqueDirs(options.workshopDirs)
    : uniqueDirs(platform.workshopDirs());
}

/** 按「显式覆盖优先，其次平台解析」的规则确定各来源目录。 */
export function resolveDirs(options: WallpaperOptions = {}): ResolvedDirs {
  const desktop =
    options.desktopWallpaper !== undefined
      ? existingFile(options.desktopWallpaper)
      : existingFile(platform.desktopWallpaper());
  const system =
    options.systemDir !== undefined
      ? existingDir(options.systemDir)
      : existingDir(platform.systemDir());
  const spotlight =
    options.spotlightDir !== undefined
      ? existingDir(options.spotlightDir)
      : existingDir(platform.spotlightDir());
  const workshop = resolveWorkshopDirs(options);
  return { desktop, system, spotlight, workshop };
}

function hasImageExtension(file: string): boolean {
  return IMAGE_EXTENSIONS.has(path.extname(file).toLowerCase());
}

function stem(file: string): string {
  return path.basename(file, path.extname(file));
}

function* walkImages(directory: string): Generator<string> {
  let names: string[];
  try {
    names = fs.readdirSync(directory);
  } catch {
    return;
  }
  names.sort(compareStrings);
  for (const name of names) {
    const full = path.join(directory, name);
    if (isDir(full)) {
      yield* walkImages(full);
    } else if (isFile(full) && hasImageExtension(full)) {
      yield full;
    }
  }
}

/** 用文件头魔数判断是否为支持的图片格式（Spotlight 缓存文件通常没有扩展名）。 */
function looksLikeImage(file: string): boolean {
  let fd: number | undefined;
  try {
    fd = fs.openSync(file, "r");
    const head = Buffer.alloc(12);
    const read = fs.readSync(fd, head, 0, 12, 0);
    const bytes = head.subarray(0, read);
    if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
      return true;
    }
    if (
      bytes.length >= 8 &&
      bytes.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))
    ) {
      return true;
    }
    const signature = bytes.subarray(0, 6).toString("latin1");
    if (signature === "GIF87a" || signature === "GIF89a") {
      return true;
    }
    if (bytes.length >= 2 && bytes[0] === 0x42 && bytes[1] === 0x4d) {
      return true;
    }
    return (
      bytes.length >= 12 &&
      bytes.subarray(0, 4).toString("latin1") === "RIFF" &&
      bytes.subarray(8, 12).toString("latin1") === "WEBP"
    );
  } catch {
    return false;
  } finally {
    if (fd !== undefined) {
      try {
        fs.closeSync(fd);
      } catch {
        // 忽略关闭失败
      }
    }
  }
}

function* walkSpotlight(directory: string): Generator<string> {
  let names: string[];
  try {
    names = fs.readdirSync(directory);
  } catch {
    return;
  }
  names.sort(compareStrings);
  for (const name of names) {
    const full = path.join(directory, name);
    if (isFile(full) && looksLikeImage(full)) {
      yield full;
    }
  }
}

function stringField(record: Record<string, unknown>, key: string): string {
  const value = record[key];
  return typeof value === "string" ? value : "";
}

function* scanWorkshopDir(workshopDir: string): Generator<[string, string]> {
  let names: string[];
  try {
    names = fs.readdirSync(workshopDir);
  } catch {
    return;
  }
  names.sort(compareStrings);
  for (const item of names) {
    const itemDir = path.join(workshopDir, item);
    const projectPath = path.join(itemDir, "project.json");
    if (!isDir(itemDir) || !isFile(projectPath)) {
      continue;
    }
    let project: unknown;
    try {
      const text = fs.readFileSync(projectPath, "utf8").replace(/^\uFEFF/, "");
      project = JSON.parse(text);
    } catch {
      continue;
    }
    if (project === null || typeof project !== "object" || Array.isArray(project)) {
      continue;
    }
    const record = project as Record<string, unknown>;
    const title = stringField(record, "title").trim();
    const type = stringField(record, "type").toLowerCase();
    const fileField = stringField(record, "file");
    const previewField = stringField(record, "preview");

    const filePath = fileField ? path.join(itemDir, fileField) : undefined;
    const previewPath = path.join(itemDir, previewField || "preview.jpg");
    let primary: string | undefined;
    if (type === "video") {
      if (filePath && isFile(filePath)) {
        primary = filePath;
      } else if (isFile(previewPath)) {
        primary = previewPath;
      }
    } else if (isFile(previewPath)) {
      primary = previewPath;
    } else if (filePath && isFile(filePath)) {
      primary = filePath;
    }
    if (primary === undefined) {
      continue;
    }

    let name: string;
    if (title) {
      name = title;
    } else if (fileField) {
      name = stem(fileField);
    } else {
      name = stem(primary) || item;
    }
    yield [name, primary];
  }
}

function* iterRaw(options: WallpaperOptions, dirs: ResolvedDirs): Generator<[string, string]> {
  if (options.includeDesktop !== false && dirs.desktop) {
    yield [stem(dirs.desktop), dirs.desktop];
  }
  if (options.includeSystem !== false && dirs.system) {
    for (const file of walkImages(dirs.system)) {
      yield [stem(file), file];
    }
  }
  if (options.includeSpotlight !== false && dirs.spotlight) {
    for (const file of walkSpotlight(dirs.spotlight)) {
      yield [stem(file), file];
    }
  }
  if (options.includeWorkshop !== false) {
    for (const workshopDir of dirs.workshop) {
      for (const entry of scanWorkshopDir(workshopDir)) {
        yield entry;
      }
    }
  }
  for (const extra of options.extraDirs ?? []) {
    const extraDir = existingDir(extra);
    if (extraDir === undefined) {
      continue;
    }
    for (const file of walkImages(extraDir)) {
      yield [stem(file), file];
    }
  }
}

function uniqueKey(base: string, parent: string, taken: Set<string>): string {
  if (!taken.has(base)) {
    return base;
  }
  const candidate = `${base} (${parent})`;
  if (!taken.has(candidate)) {
    return candidate;
  }
  let index = 2;
  while (taken.has(`${candidate} ${index}`)) {
    index += 1;
  }
  return `${candidate} ${index}`;
}

function sortedRecord(map: Map<string, string>): Record<string, string> {
  return Object.fromEntries([...map.entries()].sort((a, b) => compareStrings(a[0], b[0])));
}

/** 扫描本机壁纸，返回按名称升序排列的 {壁纸名: 绝对路径} 字典。 */
export function getWallpapers(options: WallpaperOptions = {}): Record<string, string> {
  if (process.platform !== "win32") {
    throw new UnsupportedPlatformError(
      `wallpaper scanning is only implemented for Windows in v0.1.1 (current platform: ${process.platform})`,
    );
  }
  ensureWallpaperOptions(options);
  const dirs = resolveDirs(options);
  const taken = new Set<string>();
  const seenPaths = new Set<string>();
  const collected = new Map<string, string>();
  for (const [base, file] of iterRaw(options, dirs)) {
    const absolute = path.resolve(file);
    const marker = pathKey(absolute);
    if (seenPaths.has(marker)) {
      continue;
    }
    seenPaths.add(marker);
    const parent = path.basename(path.dirname(absolute));
    const key = uniqueKey(base, parent, taken);
    taken.add(key);
    collected.set(key, absolute);
  }
  return sortedRecord(collected);
}

/** 把 {名: 路径} 反转为 {路径: 名}，路径重复时保留排序最靠前的名字。 */
export function reverseWallpapers(wallpapers: Record<string, string>): Record<string, string> {
  ensureWallpapers(wallpapers);
  const reversed = new Map<string, string>();
  for (const name of Object.keys(wallpapers).sort(compareStrings)) {
    const file = wallpapers[name];
    if (!reversed.has(file)) {
      reversed.set(file, name);
    }
  }
  return sortedRecord(reversed);
}

function normalizeExtensions(extensions?: string[] | string): Set<string> | undefined {
  if (extensions === undefined) {
    return undefined;
  }
  let items: unknown[];
  if (typeof extensions === "string") {
    items = [extensions];
  } else if (Array.isArray(extensions)) {
    items = extensions;
  } else {
    throw new WallpaperError(
      `extensions must be a string or an array of strings, got ${describeValue(extensions)}`,
    );
  }
  if (items.length === 0) {
    return undefined;
  }
  return new Set(
    items.map((item) => {
      if (typeof item !== "string") {
        throw new WallpaperError(`extensions must contain strings, got ${describeValue(item)}`);
      }
      return "." + item.replace(/^\.+/, "").toLowerCase();
    }),
  );
}

function isUnder(file: string, directory: string): boolean {
  const root = pathKey(directory).replace(/[\\/]+$/, "");
  return pathKey(file).startsWith(root + path.sep);
}

function classifySource(file: string, dirs: ResolvedDirs): WallpaperSource {
  const absolute = path.resolve(file);
  if (dirs.desktop && pathKey(absolute) === pathKey(dirs.desktop)) {
    return "desktop";
  }
  if (dirs.system && isUnder(absolute, dirs.system)) {
    return "system";
  }
  if (dirs.spotlight && isUnder(absolute, dirs.spotlight)) {
    return "spotlight";
  }
  for (const workshopDir of dirs.workshop) {
    if (isUnder(absolute, workshopDir)) {
      return "workshop";
    }
  }
  return "extra";
}

/** 按关键词、来源、扩展名筛选壁纸字典，多个条件之间是「且」的关系。 */
export function filterWallpapers(
  wallpapers: Record<string, string>,
  filter: FilterOptions = {},
): Record<string, string> {
  ensureWallpapers(wallpapers);
  if (filter === null || typeof filter !== "object" || Array.isArray(filter)) {
    throw new WallpaperError(`filter must be an object, got ${describeValue(filter)}`);
  }
  ensureWallpaperOptions(filter.options);
  const { keyword, source, extensions } = filter;
  if (keyword !== undefined && typeof keyword !== "string") {
    throw new WallpaperError(`keyword must be a string, got ${describeValue(keyword)}`);
  }
  if (source !== undefined && !SOURCES.includes(source)) {
    throw new WallpaperError(
      `unknown source: ${JSON.stringify(source)}; expected one of ${SOURCES.join(", ")}`,
    );
  }
  const wantedExtensions = normalizeExtensions(extensions);
  const wantedKeyword = keyword ? keyword.toLowerCase() : undefined;
  const dirs = source !== undefined ? resolveDirs(filter.options ?? {}) : undefined;

  const result = new Map<string, string>();
  for (const [name, file] of Object.entries(wallpapers)) {
    if (
      wantedKeyword !== undefined &&
      !name.toLowerCase().includes(wantedKeyword) &&
      !file.toLowerCase().includes(wantedKeyword)
    ) {
      continue;
    }
    if (dirs !== undefined && classifySource(file, dirs) !== source) {
      continue;
    }
    if (wantedExtensions !== undefined && !wantedExtensions.has(path.extname(file).toLowerCase())) {
      continue;
    }
    result.set(name, file);
  }
  return sortedRecord(result);
}

function copyOrLink(source: string, destination: string, mode: "copy" | "hardlink"): void {
  try {
    if (mode === "hardlink") {
      try {
        fs.linkSync(source, destination);
        return;
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EXDEV") {
          throw error;
        }
      }
    }
    fs.copyFileSync(source, destination);
  } catch (error) {
    try {
      if (fs.existsSync(destination)) {
        fs.unlinkSync(destination);
      }
    } catch {
      // 忽略清理失败
    }
    throw new WallpaperError(`failed to export ${source} -> ${destination}: ${errorMessage(error)}`);
  }
}

/** 把本地壁纸复制或硬链接到目标目录，返回 {名: 新路径}。 */
export function exportWallpapers(
  wallpapers: Record<string, string>,
  options: ExportOptions,
): Record<string, string> {
  ensureWallpapers(wallpapers);
  if (options === undefined || options === null || typeof options !== "object" || Array.isArray(options)) {
    throw new WallpaperError(`options with targetDir is required, got ${describeValue(options)}`);
  }
  const target = path.resolve(ensureNonEmptyPath(options.targetDir, "targetDir"));
  const mode = options.mode ?? "copy";
  if (mode !== "copy" && mode !== "hardlink") {
    throw new WallpaperError(
      `unknown export mode: ${JSON.stringify(mode)}; expected "copy" or "hardlink"`,
    );
  }
  try {
    fs.mkdirSync(target, { recursive: true });
  } catch (error) {
    throw new WallpaperError(`failed to create target directory ${target}: ${errorMessage(error)}`);
  }

  const used = new Set<string>();
  const result = new Map<string, string>();
  for (const name of Object.keys(wallpapers).sort(compareStrings)) {
    const source = wallpapers[name];
    if (!isFile(source)) {
      throw new WallpaperError(`wallpaper file not found: ${source}`);
    }
    const base = path.basename(source);
    const ext = path.extname(base);
    const fileStem = base.slice(0, base.length - ext.length);
    let candidate = base;
    let index = 2;
    while (used.has(pathKey(candidate))) {
      candidate = `${fileStem}_${index}${ext}`;
      index += 1;
    }
    const destination = path.join(target, candidate);
    if (fs.existsSync(destination)) {
      continue;
    }
    copyOrLink(source, destination, mode);
    used.add(pathKey(candidate));
    result.set(name, destination);
  }
  return sortedRecord(result);
}
