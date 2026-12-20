/** Windows 平台路径解析：注册表、环境变量与 Steam 库目录。 */
import { spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";

const WORKSHOP_APP_ID = "431960";
const LIBRARY_PATH_RE = /"path"\s+"([^"]+)"/gi;

/** 通过 PowerShell 读取注册表字符串值，失败时返回 undefined。 */
function readRegistry(hive: "HKCU" | "HKLM", subKey: string, valueName: string): string | undefined {
  if (process.platform !== "win32") {
    return undefined;
  }
  const psPath = `${hive}:\\${subKey}`;
  const script = [
    "$ErrorActionPreference = 'SilentlyContinue'",
    "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8",
    `$item = Get-ItemProperty -LiteralPath '${psPath}' -Name '${valueName}'`,
    `if ($null -ne $item) { [Console]::Out.Write([string]$item.'${valueName}') }`,
  ].join("; ");
  try {
    const result = spawnSync("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", script], {
      encoding: "utf8",
      windowsHide: true,
      timeout: 15000,
    });
    if (result.status !== 0 || !result.stdout) {
      return undefined;
    }
    const value = result.stdout.trim();
    return value.length > 0 ? value : undefined;
  } catch {
    return undefined;
  }
}

export function desktopWallpaper(): string | undefined {
  const value = readRegistry("HKCU", "Control Panel\\Desktop", "Wallpaper");
  if (!value) {
    return undefined;
  }
  const resolved = path.resolve(value);
  return fs.existsSync(resolved) && fs.statSync(resolved).isFile() ? resolved : undefined;
}

export function systemDir(): string | undefined {
  const root = process.env.SystemRoot || process.env.WINDIR;
  return root ? path.join(root, "Web", "Wallpaper") : undefined;
}

export function spotlightDir(): string | undefined {
  const local = process.env.LOCALAPPDATA;
  return local
    ? path.join(
        local,
        "Packages",
        "Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy",
        "LocalState",
        "Assets",
      )
    : undefined;
}

function libraryFolders(steamRoot: string): string[] {
  const vdf = path.join(steamRoot, "steamapps", "libraryfolders.vdf");
  try {
    const text = fs.readFileSync(vdf, "utf8");
    const result: string[] = [];
    for (const match of text.matchAll(LIBRARY_PATH_RE)) {
      result.push(match[1].replace(/\\\\/g, "\\"));
    }
    return result;
  } catch {
    return [];
  }
}

export function workshopDirs(): string[] {
  const roots: string[] = [];
  const registryEntries: Array<["HKCU" | "HKLM", string, string]> = [
    ["HKCU", "Software\\Valve\\Steam", "SteamPath"],
    ["HKLM", "SOFTWARE\\WOW6432Node\\Valve\\Steam", "InstallPath"],
    ["HKLM", "SOFTWARE\\Valve\\Steam", "InstallPath"],
  ];
  for (const [hive, subKey, name] of registryEntries) {
    const value = readRegistry(hive, subKey, name);
    if (value) {
      roots.push(path.normalize(value));
    }
  }
  const programFilesX86 = process.env["ProgramFiles(x86)"];
  if (programFilesX86) {
    roots.push(path.join(programFilesX86, "Steam"));
  }

  const candidates: string[] = [];
  for (const steam of roots) {
    if (!fs.existsSync(steam) || !fs.statSync(steam).isDirectory()) {
      continue;
    }
    candidates.push(path.join(steam, "steamapps", "workshop", "content", WORKSHOP_APP_ID));
    for (const library of libraryFolders(steam)) {
      if (fs.existsSync(library) && fs.statSync(library).isDirectory()) {
        candidates.push(path.join(library, "steamapps", "workshop", "content", WORKSHOP_APP_ID));
      }
    }
  }

  const result: string[] = [];
  const seen = new Set<string>();
  for (const candidate of candidates) {
    const resolved = path.resolve(candidate);
    const marker = process.platform === "win32" ? resolved.toLowerCase() : resolved;
    if (seen.has(marker)) {
      continue;
    }
    if (!fs.existsSync(resolved) || !fs.statSync(resolved).isDirectory()) {
      continue;
    }
    seen.add(marker);
    result.push(resolved);
  }
  return result;
}
