# local-wallpapers — From Zero to Published (Full Tutorial)

> For developers who want to reuse wallpapers already installed on their
> machine, and for maintainers who ship this library.
> Four bindings: Python, TypeScript / JavaScript and Rust, with identical
> behaviour defined in [`SPEC.md`](SPEC.md).

## Contents

1. [Introduction and platform support](#1-introduction-and-platform-support)
2. [Installation](#2-installation)
3. [Quick start](#3-quick-start)
4. [API reference](#4-api-reference)
5. [Key naming, collisions, ordering and encoding](#5-key-naming-collisions-ordering-and-encoding)
6. [Video thumbnails and ffmpeg](#6-video-thumbnails-and-ffmpeg)
7. [Local testing and development](#7-local-testing-and-development)
8. [Contributing](#8-contributing)
9. [FAQ](#9-faq)
10. [Publishing to PyPI / npm / crates.io](#10-publishing-to-pypi--npm--cratesio)
11. [Easter egg: local_wallpaper_Developer](#11-easter-egg-local_wallpaper_developer)

## 1. Introduction and platform support

`local-wallpapers` does one thing well: **find wallpapers that already exist
on the local machine and return a `{name: absolute_path}` dictionary**, then
offers small helpers around that dictionary (reverse, filter, export, video
thumbnails, workshop guide mode).

### Sources (fixed collection order)

| Order | `source` | Location | Notes |
| --- | --- | --- | --- |
| 1 | `desktop` | Registry `HKCU\Control Panel\Desktop` → `Wallpaper` | ignored when the file does not exist |
| 2 | `system` | `%SystemRoot%\Web\Wallpaper` (recursive) | image extensions only: `.jpg .jpeg .png .bmp .gif .webp .tif .tiff` |
| 3 | `spotlight` | `%LOCALAPPDATA%\Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\LocalState\Assets` | files usually have no extension; detected by magic bytes (JPEG / PNG / GIF / BMP / WEBP) |
| 4 | `workshop` | Steam `steamapps\workshop\content\431960\<item_id>` | Wallpaper Engine items, reads `project.json` |
| 5 | `extra` | `extra_dirs` option | same recursion and extension rules as `system` |

A file path is collected only once (case-insensitive on Windows); earlier
sources win.

### Platform support

| Capability | Windows | macOS / Linux |
| --- | --- | --- |
| `get_wallpapers` scanning | ✅ implemented in v0.1.1 | ❌ `UnsupportedPlatformError` |
| `reverse_wallpapers`, `filter_wallpapers`, `export_wallpapers` | ✅ | ✅ |
| `make_video_thumbnail` | ✅ | ✅ |
| `open_workshop_item`, `wait_for_workshop_item` | ✅ | ✅ |

### Design principles

- **Read-only by default** — scanning never modifies, moves or deletes files.
  Only `export_wallpapers` writes, and only into the directory you pass in.
- **Zero third-party runtime dependencies** — Python stdlib only, Node built-ins
  only, Rust core uses `std` (plus the tiny `windows-sys` for registry reads).
- **Nothing hard-coded** — every path comes from the registry, environment
  variables or caller options.
- **One behaviour, four bindings** — all bindings are tested against the same
  fixtures in `shared/fixtures`.

## 2. Installation

### Python

```bash
pip install local-wallpapers
# from source
pip install ./packages/python
```

Requires Python ≥ 3.9.

### JavaScript / TypeScript (npm)

```bash
npm install local-wallpapers
```

One package ships ESM (`dist/esm`), CommonJS (`dist/cjs`) and type
declarations (`dist/types`); `exports` in `package.json` wires them up.

```bash
cd packages/js && npm install && npm run build
```

Requires Node ≥ 18.

### Rust (crates.io)

```bash
cargo add local-wallpapers
```

```toml
[dependencies]
local-wallpapers = { path = "./packages/rust" }
# core only, without thumbnails:
# local-wallpapers = { version = "0.1.1", default-features = false }
```

The `thumbnail` feature is enabled by default.

## 3. Quick start

```python
from local_wallpapers import get_wallpapers

for name, path in get_wallpapers().items():
    print(f"{name} -> {path}")
```

```ts
import { getWallpapers } from "local-wallpapers";

const wallpapers = getWallpapers(); // Record<string, string>
```

```js
const { getWallpapers } = require("local-wallpapers");
```

```rust
use local_wallpapers::get_wallpapers;

fn main() -> Result<(), local_wallpapers::Error> {
    let wallpapers = get_wallpapers()?; // BTreeMap<String, String>
    for (name, path) in &wallpapers {
        println!("{name} -> {path}");
    }
    Ok(())
}
```

Runnable examples live in the repository:

```bash
python packages/python/examples/demo.py
node packages/js/examples/demo.mjs
cargo run --example list --manifest-path packages/rust/Cargo.toml
```

## 4. API reference

### 4.1 `get_wallpapers` / `getWallpapers`

Options (all optional):

| Python / Rust field | JS / TS field | Default | Meaning |
| --- | --- | --- | --- |
| `include_desktop` | `includeDesktop` | `true` | scan the current desktop wallpaper |
| `include_system` | `includeSystem` | `true` | scan the system wallpaper directory |
| `include_spotlight` | `includeSpotlight` | `true` | scan the Spotlight cache |
| `include_workshop` | `includeWorkshop` | `true` | scan Wallpaper Engine workshop folders |
| `extra_dirs` | `extraDirs` | `[]` | additional directories to scan (recursive, image extensions) |
| `desktop_wallpaper` | `desktopWallpaper` | unset | override the desktop wallpaper path |
| `system_dir` | `systemDir` | unset | override the system wallpaper directory |
| `spotlight_dir` | `spotlightDir` | unset | override the Spotlight assets directory |
| `workshop_dirs` | `workshopDirs` | `[]` | override workshop content directories |

Returns `{name: absolute_path}` sorted ascending by name. On non-Windows
platforms it raises `UnsupportedPlatformError` / returns
`Error::UnsupportedPlatform`. Missing directories are skipped silently.

Workshop item rules:

- `type == "video"`: primary file is `<item>/<file>` (fallback: preview image).
- any other type (`scene`, `web`, ...): primary file is the preview image
  (`preview` field, default `preview.jpg`; fallback: `<item>/<file>`).
- items without either file are skipped.
- name: trimmed non-empty `title`, else stem of `file`, else stem of the
  primary path, else the item directory name.

### 4.2 `reverse_wallpapers` / `reverseWallpapers`

`{name: path}` → `{path: name}`, sorted by path. Paths are kept verbatim. If
several names share a path, the name that sorts first wins.

### 4.3 `filter_wallpapers` / `filterWallpapers`

All conditions are optional and combined with AND:

- `keyword` — case-insensitive substring match on the name or the path.
- `source` — `desktop`, `system`, `spotlight`, `workshop` or `extra`
  (unknown values raise `WallpaperError` / `Error::InvalidArgument`).
- `extensions` — string or list, leading dot optional, case-insensitive.
- `options` — directory overrides used to classify `source` (handy in tests).

```rust
let videos = filter_wallpapers(&wallpapers, &Filter::new().source("workshop").extensions(["mp4"]))?;
```

### 4.4 `export_wallpapers` / `exportWallpapers`

- `mode`: `copy` (default) or `hardlink`.
- Creates `target_dir` recursively.
- Destination file name is the source base name; collisions inside one call
  become `<stem>_2<ext>`, `<stem>_3<ext>`, ...
- Existing destination files are skipped (never overwritten) and omitted from
  the returned `{name: destination}` dictionary.
- Missing source files raise an error.
- `hardlink` falls back to a copy on cross-device errors (`EXDEV` /
  `ERROR_NOT_SAME_DEVICE`).

### 4.5 `make_video_thumbnail` / `makeVideoThumbnail`

Options: `output_path` / `outputPath` (default
`<video_dir>/<video_stem>.thumbnail.jpg`), `overwrite` (default `false`),
`ffmpeg_path` / `ffmpegPath` (required tool), `ffprobe_path` / `ffprobePath`
(optional; falls back to parsing `ffmpeg` output).

Behaviour: probes duration with `ffprobe`, falling back to the `Duration:` line
of `ffmpeg -i` when ffprobe is missing or fails; captures at `0s` for videos shorter
than 1 second, otherwise `min(duration * 10%, 5s)`; runs

```
ffmpeg -nostdin -hide_banner -loglevel error -y -ss <ts> -i <video> -frames:v 1 -q:v 2 <output>
```

retries once at `0s` if the first attempt fails, removes partial output and
raises `ThumbnailError` / `Error::Thumbnail` on failure. Each ffmpeg/ffprobe
run has a 120-second timeout, and the output must start with the JPEG magic
`FF D8 FF`. Returns the absolute output path.

### 4.6 Workshop helpers

- `workshop_url(item_id)` → `steam://url/CommunityFilePage/<item_id>`.
- `open_workshop_item(item_id)` opens that URL with the OS default handler.
- `wait_for_workshop_item(item_id, timeout, interval)` polls the workshop
  directories until `<dir>/<item_id>/project.json` exists and returns the item
  directory; raises `WorkshopTimeoutError` on timeout and a configuration error
  when no workshop directory can be resolved. `item_id` must be ASCII digits.
- JS/TS `waitForWorkshopItem` is async and takes `{ timeoutSeconds,
  intervalSeconds, options }`.

### 4.7 Errors

| Python / JS class | Rust variant | When |
| --- | --- | --- |
| `WallpaperError` | `InvalidArgument` / `Other` / `Io` | invalid arguments, missing files on export, unknown source/mode |
| `UnsupportedPlatformError` | `UnsupportedPlatform` | scanning on a non-Windows platform |
| `ThumbnailError` | `Thumbnail` | missing ffmpeg, corrupt video, output exists |
| `WorkshopTimeoutError` | `WorkshopTimeout` | workshop item did not appear in time |

## 5. Key naming, collisions, ordering and encoding

- Base name: file stem (last extension removed); Spotlight files have no
  extension so the full file name is used; workshop items follow 4.1.
- Collision: `name` → `name (parent_dir)` → `name (parent_dir) 2` → `3` ...
- Ordering: keys ascending by Unicode code point; directory entries sorted by
  name at every level (JS object integer-like keys follow JS semantics).
- Paths: absolute, native separators, no symlink resolution, UTF-8 strings
  (Rust falls back with `to_string_lossy`). Path deduplication and source
  classification are case-insensitive on Windows.

## 6. Video thumbnails and ffmpeg

Install ffmpeg so that `ffmpeg` is on `PATH` (`ffprobe` is optional):

```powershell
winget install Gyan.FFmpeg   # Windows
```

```bash
brew install ffmpeg          # macOS
sudo apt-get install -y ffmpeg  # Debian / Ubuntu
```

Core scanning and dictionary helpers never need ffmpeg. You can also point to
explicit executables via `ffmpeg_path` / `ffprobe_path`, or disable the Rust
`thumbnail` feature entirely.

## 7. Local testing and development

```bash
# Python
pip install -e ./packages/python && pytest packages/python/tests

# JS / TS
cd packages/js && npm install && npm test

# Rust
cd packages/rust && cargo test
```

`shared/fixtures/root/` mimics a real machine (desktop, system, Spotlight,
workshop, extra) and `shared/fixtures/expected.json` holds the expected
dictionary (paths relative to `shared/fixtures/`). All bindings run the same
assertions with:

```
desktop_wallpaper = root/desktop/current.jpg
system_dir        = root/system
spotlight_dir     = root/spotlight/Assets
workshop_dirs     = [root/workshop/431960]
extra_dirs        = [root/extra]
```

When adding a fixture: update `docs/SPEC.md` first, then the fixture files and
`expected.json`, then add an assertion in each binding.

## 8. Contributing

- Change `docs/SPEC.md` before changing behaviour.
- Keep all four bindings aligned; follow each language's naming conventions
  (the easter egg function is the only exception).
- No new runtime dependencies without discussion.
- Scanning stays read-only.
- Run all three test suites before opening a PR.

## 9. FAQ

**Why are my Wallpaper Engine wallpapers missing?**
Make sure Steam / Wallpaper Engine is installed, `steamapps\workshop\content\431960`
exists, and the items were actually downloaded through Steam. You can pass
`workshop_dirs` explicitly.

**Why does scanning fail on macOS / Linux?**
v0.1.1 only implements the Windows scanner. Helpers, thumbnails and workshop
polling work everywhere.

**`ffmpeg not found in PATH`?**
Install ffmpeg (and optionally ffprobe) or pass `ffmpeg_path` / `ffprobe_path`.

**Why does a scene/web workshop item point to a `.jpg`?**
Those items have no single media file, so the preview image represents them;
video items point to the video file.

**Does export overwrite my files?**
No. Existing destination files are skipped and omitted from the returned map.

## 10. Publishing to PyPI / npm / crates.io

### Versioning

Semantic versioning `MAJOR.MINOR.PATCH`. Bump every location together:
`packages/python/pyproject.toml`, `packages/python/src/local_wallpapers/__init__.py`,
`packages/js/package.json`, `packages/js/src/index.ts`,
`packages/rust/Cargo.toml`, `packages/rust/src/lib.rs`.

### PyPI

```bash
python -m pip install build twine
python -m build packages/python
python -m twine check packages/python/dist/*
python -m twine upload --repository testpypi packages/python/dist/*   # verify first
python -m twine upload packages/python/dist/*
```

Use an API token (`TWINE_USERNAME=__token__`, `TWINE_PASSWORD=pypi-...`), or
configure Trusted Publishing in the PyPI project settings (recommended for CI).

### npm

```bash
cd packages/js
npm install && npm test
npm pack --dry-run
npm publish --access public
```

`files` only includes `dist`, and `prepublishOnly` rebuilds automatically.

### crates.io

```bash
cd packages/rust
cargo test
cargo package --allow-dirty
cargo publish
```

Add `repository` / `documentation` to `Cargo.toml` once the repository URL is
final.

### One-click release script

```bash
python scripts/release.py                        # dry run: check + build only
python scripts/release.py --target python
python scripts/release.py --publish --target python
python scripts/release.py --publish --target js
python scripts/release.py --publish --target rust
python scripts/release.py --publish --target all
```

Credentials are read from the environment only:

| Target | Environment variables |
| --- | --- |
| PyPI | `TWINE_USERNAME`, `TWINE_PASSWORD` |
| npm | `NODE_AUTH_TOKEN` |
| crates.io | `CARGO_REGISTRY_TOKEN` |

### GitHub Actions

Pushing a `v*` tag triggers `.github/workflows/publish.yml`, which publishes to
PyPI (Trusted Publishing, environment `pypi`), npm (`NPM_TOKEN` secret) and
crates.io (`CARGO_REGISTRY_TOKEN` secret). Every push / PR runs
`.github/workflows/ci.yml` on Windows and Ubuntu.

## 11. Easter egg: local_wallpaper_Developer

All four bindings export the same function name `local_wallpaper_Developer`.
Calling it prints and returns:

```text
作者:Zeray
github项目地址:https://github.com/Zeray-World/local-wallpapers-lib
```

```python
from local_wallpapers import local_wallpaper_Developer
local_wallpaper_Developer()
```

```ts
import { local_wallpaper_Developer } from "local-wallpapers";
local_wallpaper_Developer();
```

```rust
use local_wallpapers::local_wallpaper_Developer;
local_wallpaper_Developer();
```

- The returned string is `"作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib"` (no trailing newline).
- It has no effect on any core feature: no I/O, no network, no state changes.
- The exact spelling `local_wallpaper_Developer` is kept on purpose in every
  language (Rust uses `#[allow(non_snake_case)]`).

---

*Happy wallpaper hunting!* 🎉
