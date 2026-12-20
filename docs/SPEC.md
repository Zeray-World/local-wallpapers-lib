# local-wallpapers Specification

Version: `0.1.1`

This document is the single source of truth for every language binding
(Python, TypeScript/JavaScript, Rust). If an implementation disagrees with this
file, the implementation is wrong. All bindings are verified against the same
shared fixtures in `shared/fixtures/`.

## 1. Scope

`local-wallpapers` locates wallpapers that already exist on the local machine
and exposes them as a simple `{name: absolute_path}` dictionary, plus small
helpers to reverse, filter, export and preview them.

- Scanning (`get_wallpapers`) is implemented for **Windows** in v0.1.1.
  Other platforms raise `UnsupportedPlatformError`.
- Helpers that only work on a dictionary (`reverse_wallpapers`,
  `filter_wallpapers`, `export_wallpapers`) and `make_video_thumbnail` are
  platform independent.
- The library never modifies, moves or deletes wallpaper files. Only
  `export_wallpapers` writes new files, and only into the directory the caller
  passes in.
- No runtime third-party dependencies in any binding. `ffmpeg` (and optionally
  `ffprobe`) are invoked as external processes only by `make_video_thumbnail`.

## 2. Public API names

| Capability | Python | TypeScript / JavaScript | Rust |
| --- | --- | --- | --- |
| Scan wallpapers | `get_wallpapers(options=None)` | `getWallpapers(options?)` | `get_wallpapers()` / `get_wallpapers_with(&options)` |
| Reverse dictionary | `reverse_wallpapers(wallpapers)` | `reverseWallpapers(wallpapers)` | `reverse_wallpapers(&wallpapers)` |
| Filter dictionary | `filter_wallpapers(wallpapers, *, keyword=None, source=None, extensions=None, options=None)` | `filterWallpapers(wallpapers, filter?)` | `filter_wallpapers(&wallpapers, &filter)` |
| Export wallpapers | `export_wallpapers(wallpapers, target_dir, mode="copy")` | `exportWallpapers(wallpapers, options)` | `export_wallpapers(&wallpapers, target_dir, mode)` |
| Video thumbnail | `make_video_thumbnail(video_path, options=None)` | `makeVideoThumbnail(videoPath, options?)` | `make_video_thumbnail(&path, Option<&ThumbnailOptions>)` |
| Open workshop page | `open_workshop_item(item_id)` | `openWorkshopItem(itemId)` | `open_workshop_item(&item_id)` |
| Wait for workshop item | `wait_for_workshop_item(item_id, timeout=300, interval=1.0, options=None)` | `waitForWorkshopItem(itemId, options?)` | `wait_for_workshop_item(&item_id, timeout)` / `wait_for_workshop_item_with(...)` |
| Easter egg | `local_wallpaper_Developer()` | `local_wallpaper_Developer()` | `local_wallpaper_Developer()` |

The easter egg function keeps the exact spelling `local_wallpaper_Developer`
in every language. All other names follow each language's conventions
(`snake_case` for Python/Rust, `camelCase` for JS/TS).

## 3. `get_wallpapers`

Returns `{name: absolute_path}` sorted ascending by `name` (Unicode code point
order). Paths use the native separator of the host platform and are absolute.

### 3.1 Sources and collection order

Sources are collected in this fixed order:

1. `desktop` – the current desktop wallpaper
2. `system` – the Windows system wallpaper directory
3. `spotlight` – Windows Spotlight cached images
4. `workshop` – local Wallpaper Engine workshop items (Steam app `431960`)
5. `extra` – directories supplied through `options.extra_dirs`

If two sources resolve to the **same absolute path** (compared
case-insensitively on Windows), only the first occurrence is kept.

### 3.2 Source rules

**desktop**
- Value of registry `HKCU\Control Panel\Desktop` → `Wallpaper`, or
  `options.desktop_wallpaper` when set (tests and callers may override).
- Ignored when empty or when the file does not exist.

**system**
- `options.system_dir`, otherwise `%SystemRoot%\Web\Wallpaper` (recursive).
- Only files with an image extension (case-insensitive):
  `.jpg .jpeg .png .bmp .gif .webp .tif .tiff`.
- Directory entries are visited in ascending name order at every level
  (directories and files sorted together by name).

**spotlight**
- `options.spotlight_dir`, otherwise
  `%LOCALAPPDATA%\Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\LocalState\Assets`.
- Cached files usually have no extension, so the image type is detected from
  the first bytes of the file (magic numbers):

  | Type | Bytes |
  | --- | --- |
  | JPEG | `FF D8 FF` |
  | PNG | `89 50 4E 47 0D 0A 1A 0A` |
  | GIF | `GIF87a` or `GIF89a` |
  | BMP | `BM` |
  | WEBP | `RIFF` at offset 0 and `WEBP` at offset 8 |

- Files that match none of the signatures are ignored. Files are visited in
  ascending name order.

**workshop**
- `options.workshop_dirs` when non-empty, otherwise auto-detected:
  - Steam roots from registry `HKCU\Software\Valve\Steam` → `SteamPath`,
    `HKLM\SOFTWARE\WOW6432Node\Valve\Steam` → `InstallPath`,
    `HKLM\SOFTWARE\Valve\Steam` → `InstallPath`, plus
    `%ProgramFiles(x86)%\Steam` as a fallback.
  - Additional libraries listed in each root's
    `steamapps\libraryfolders.vdf` (`"path" "<dir>"` entries).
  - Each candidate workshop directory is
    `<steam_or_library>\steamapps\workshop\content\431960`; only existing
    directories are used, duplicates are removed case-insensitively.
- Items are the sub-directories of a workshop directory that contain a
  `project.json`, visited in ascending directory-name order.
- `project.json` fields used: `title`, `type`, `file`, `preview`.
- Primary path of an item:
  - `type == "video"`: `<item>/<file>` if it exists, otherwise the preview
    image, otherwise `<item>/<file>`.
  - any other type (`scene`, `web`, `application`, missing, ...): the preview
    image (`<item>/<preview>`, `preview` defaults to `preview.jpg`) if it
    exists, otherwise `<item>/<file>`.
  - If neither exists, the item is skipped.
- Name of an item:
  1. `title`, trimmed, when non-empty;
  2. otherwise the file stem of `file`;
  3. otherwise the file stem of the primary path;
  4. otherwise the item directory name.

**extra**
- Every directory in `options.extra_dirs` is scanned recursively with the same
  extension filter and ordering as `system`.

### 3.3 Key naming and collisions

- Base name is the file stem (file name without its last extension), except
  workshop items which use the rules in 3.2.
- If the base name is already taken, try `"<name> (<parent_dir_name>)"`.
- If that is also taken, try `"<name> (<parent_dir_name>) 2"`, then `... 3`,
  and so on until a free key is found. `parent_dir_name` is the name of the
  directory directly containing the file.

### 3.4 Options

| Option | Default | Meaning |
| --- | --- | --- |
| `include_desktop` / `includeDesktop` | `true` | scan source `desktop` |
| `include_system` / `includeSystem` | `true` | scan source `system` |
| `include_spotlight` / `includeSpotlight` | `true` | scan source `spotlight` |
| `include_workshop` / `includeWorkshop` | `true` | scan source `workshop` |
| `extra_dirs` / `extraDirs` | `[]` | extra directories to scan (`extra`) |
| `desktop_wallpaper` / `desktopWallpaper` | unset | override current desktop wallpaper path |
| `system_dir` / `systemDir` | unset | override system wallpaper directory |
| `spotlight_dir` / `spotlightDir` | unset | override Spotlight assets directory |
| `workshop_dirs` / `workshopDirs` | `[]` | override workshop directories |

Missing or unreadable source directories are skipped silently; they are not an
error.

## 4. `reverse_wallpapers(wallpapers)`

- Input `{name: path}`, output `{path: name}` sorted ascending by `path`.
- Paths are used verbatim as output keys (no normalization).
- If several names map to the same path, the name that sorts first by Unicode
  code point wins; later ones are ignored (never silently overwritten).

## 5. `filter_wallpapers(wallpapers, filter)`

All conditions are optional and combined with AND:

- `keyword`: case-insensitive substring match against the **name** or the
  **path**.
- `source`: one of `desktop`, `system`, `spotlight`, `workshop`, `extra`.
  Unknown source values raise `WallpaperError`. The source of an entry is
  derived from its path using the same directory resolution as
  `get_wallpapers` (options override, registry/env otherwise):
  `desktop` if the path equals the resolved desktop wallpaper (case-insensitive
  on Windows), `system` if inside the system directory, `spotlight` if inside
  the Spotlight directory, `workshop` if inside any workshop directory,
  otherwise `extra`.
- `extensions`: list of extensions such as `"mp4"` or `".mp4"` (leading dot
  optional, case-insensitive). Matches when the entry path's last extension is
  in the list.

With no conditions the result is a sorted copy of the input.

## 6. `export_wallpapers(wallpapers, target_dir, mode)`

- `mode` is `"copy"` (default) or `"hardlink"`; anything else raises
  `WallpaperError`.
- `target_dir` is created (recursively) if missing.
- Destination file name is the source file's base name. If that name is
  already used by a different exported file in the same call, the destination
  becomes `<stem>_2<ext>`, `<stem>_3<ext>`, ...
- If the destination file already exists, the entry is skipped and not
  overwritten; skipped entries are not present in the returned dictionary.
- Missing source files raise `WallpaperError`.
- `hardlink` falls back to a copy only when the OS reports a cross-device link
  error (`EXDEV` / `ERROR_NOT_SAME_DEVICE`); other failures raise
  `WallpaperError`.
- Returns `{name: destination_path}` sorted ascending by `name`, containing
  only entries that were newly written.

## 7. `make_video_thumbnail(video_path, options)`

Options (all optional):

| Option | Default | Meaning |
| --- | --- | --- |
| `output_path` / `outputPath` | `<video_dir>/<video_stem>.thumbnail.jpg` | output JPG path |
| `overwrite` | `false` | allow replacing an existing output file |
| `ffmpeg_path` / `ffmpegPath` | `ffmpeg` from `PATH` | ffmpeg executable |
| `ffprobe_path` / `ffprobePath` | `ffprobe` from `PATH` if present | optional ffprobe executable; when missing or failing, duration is parsed from `ffmpeg` output |

Behaviour:

1. Missing video file, unreadable video, missing `ffmpeg` → `ThumbnailError`.
2. Duration is read with `ffprobe`; when `ffprobe` is missing or fails, it is
   parsed from the `Duration:` line of `ffmpeg -i` output. Unparseable or
   non-positive duration → `ThumbnailError`.
3. Capture timestamp: `0` when duration `< 1s`, otherwise
   `min(duration * 0.1, 5s)`.
4. If the output file exists and `overwrite` is false → `ThumbnailError`.
   Parent directories of the output path are created.
5. ffmpeg is run as:
   `ffmpeg -nostdin -hide_banner -loglevel error -y -ss <ts> -i <video> -frames:v 1 -q:v 2 <output>`
   with `<ts>` formatted with 3 decimals.
6. If ffmpeg fails when `<ts>` > 0, retry once at `0`. Any failure (or a
   missing/empty output, or output that does not start with the JPEG magic
   `FF D8 FF`) removes partial output and raises `ThumbnailError`.
7. Every `ffmpeg` / `ffprobe` invocation is limited to 120 seconds; a timeout
   is treated as a failure.
8. Returns the absolute path of the generated JPG.

## 8. Workshop helpers

- `item_id` must be a non-empty string of ASCII digits, otherwise
  `WallpaperError`.
- `open_workshop_item(item_id)` asks the OS to open
  `steam://url/CommunityFilePage/<item_id>`. It never logs in and never
  downloads anything itself.
- `wait_for_workshop_item(item_id, timeout, interval)` polls every workshop
  directory for `<dir>/<item_id>/project.json`. As soon as it exists, returns
  the absolute item directory path. When `timeout` elapses first →
  `WorkshopTimeoutError`. No workshop directory can be resolved at all →
  `WallpaperError`. `interval` defaults to 1 second, `timeout` to 300 seconds.
  A non-positive timeout performs a single check.

## 9. Easter egg

`local_wallpaper_Developer()` prints and returns exactly:

```
作者:Zeray
github项目地址:https://github.com/Zeray-World/local-wallpapers-lib
```

The returned string is
`"作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib"`
(no trailing newline).

## 10. Errors

| Error | Raised when |
| --- | --- |
| `WallpaperError` | base class; invalid arguments, missing files during export, unknown source/mode, etc. |
| `UnsupportedPlatformError` | `get_wallpapers` on a platform without a scanner (extends `WallpaperError`) |
| `ThumbnailError` | thumbnail generation failed (extends `WallpaperError`) |
| `WorkshopTimeoutError` | workshop item did not appear before timeout (extends `WallpaperError`) |

Rust exposes one `Error` enum with variants `Io`, `UnsupportedPlatform`,
`Thumbnail`, `WorkshopTimeout`, `InvalidArgument`, `Other`; it implements
`std::fmt::Display` and `std::error::Error`.

## 11. Conformance fixtures

`shared/fixtures/root/` is a fake machine layout (desktop, system, spotlight,
workshop, extra). `shared/fixtures/expected.json` maps keys to paths relative
to `shared/fixtures/`. Every binding runs the same assertions with these
options:

```
desktop_wallpaper = root/desktop/current.jpg
system_dir        = root/system
spotlight_dir     = root/spotlight/Assets
workshop_dirs     = [root/workshop/431960]
extra_dirs        = [root/extra]
```

and must reproduce `expected.json` exactly (relative paths resolved against
`shared/fixtures/`).
