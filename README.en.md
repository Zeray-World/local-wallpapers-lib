# local-wallpapers

[中文 README](README.md)

Find the wallpapers that **already exist on your machine** and get them as a
plain `{name: absolute_path}` dictionary — in one call. Built for Python, Rust
and TypeScript / JavaScript with identical behaviour, zero third-party runtime
dependencies, and a shared conformance suite.

```python
from local_wallpapers import get_wallpapers

print(get_wallpapers())
# {"img0": "C:\\Windows\\Web\\Wallpaper\\Windows\\img0.jpg", ...}
```

## Why

If you use Wallpaper Engine (or just like Windows Spotlight wallpapers), your
machine already holds dozens of great wallpapers — but they are scattered
across the registry, system folders, Spotlight cache and Steam workshop
folders. `local-wallpapers` collects them into one tidy dictionary so your app,
script or game tool can reuse them without digging through the filesystem.

## Features

- **One call, one dictionary** — `{wallpaper name: absolute path}`, sorted by
  name, deduplicated by path, deterministic across runs.
- **Five sources** — current desktop wallpaper, Windows system wallpapers,
  Windows Spotlight cache (detected by magic bytes, no extension needed),
  Wallpaper Engine workshop items (Steam app `431960`), and any extra folders
  you add.
- **Helpful helpers** — reverse the dictionary, filter by keyword / source /
  extension, copy or hardlink wallpapers to a folder you control.
- **Video thumbnails** — one optional function that shells out to `ffmpeg` to
  create a JPG thumbnail of any video wallpaper.
- **Workshop guide mode** — open a Steam workshop page and wait until the item
  appears locally; credentials and downloads stay inside the official Steam
  client.
- **Four bindings, one spec** — Python, TypeScript, JavaScript (ESM + CJS +
  types) and Rust all pass the same shared fixtures in
  [`shared/fixtures`](shared/fixtures).
- **Read-only by default** — scanning never modifies, moves or deletes files.

## Installation

| Language | Command |
| --- | --- |
| Python | `pip install local-wallpapers` |
| JavaScript / TypeScript | `npm install local-wallpapers` |
| Rust | `cargo add local-wallpapers` |

Using the repository directly:

```bash
pip install ./packages/python
(cd packages/js && npm install && npm run build)
# Rust: local-wallpapers = { path = "./packages/rust" }
```

## Quick start

### Python

```python
from local_wallpapers import (
    export_wallpapers,
    filter_wallpapers,
    get_wallpapers,
    local_wallpaper_Developer,
    make_video_thumbnail,
    reverse_wallpapers,
)

wallpapers = get_wallpapers()
print(len(wallpapers), "wallpapers")

videos = filter_wallpapers(wallpapers, source="workshop", extensions=["mp4"])
exported = export_wallpapers(videos, "./my_wallpapers", mode="copy")
thumbnail = make_video_thumbnail(next(iter(videos.values())))
print(reverse_wallpapers(wallpapers))
local_wallpaper_Developer()
```

### TypeScript / JavaScript

```ts
import {
  exportWallpapers,
  filterWallpapers,
  getWallpapers,
  local_wallpaper_Developer,
  makeVideoThumbnail,
  reverseWallpapers,
} from "local-wallpapers";

const wallpapers = getWallpapers();
const videos = filterWallpapers(wallpapers, { source: "workshop", extensions: "mp4" });
exportWallpapers(videos, { targetDir: "./my_wallpapers", mode: "copy" });
makeVideoThumbnail(Object.values(videos)[0]);
console.log(reverseWallpapers(wallpapers));
local_wallpaper_Developer();
```

CommonJS works too: `const { getWallpapers } = require("local-wallpapers");`

### Rust

```rust
use local_wallpapers::{
    export_wallpapers, filter_wallpapers, get_wallpapers, local_wallpaper_Developer,
    reverse_wallpapers, ExportMode, Filter,
};

fn main() -> Result<(), local_wallpapers::Error> {
    let wallpapers = get_wallpapers()?;
    let videos = filter_wallpapers(&wallpapers, &Filter::new().source("workshop").extensions(["mp4"]))?;
    export_wallpapers(&videos, "./my_wallpapers", ExportMode::Copy)?;
    println!("{:?}", reverse_wallpapers(&wallpapers));
    local_wallpaper_Developer();
    Ok(())
}
```

## API overview

| Capability | Python | TypeScript / JavaScript | Rust |
| --- | --- | --- | --- |
| Scan wallpapers | `get_wallpapers(options=None)` | `getWallpapers(options?)` | `get_wallpapers()` / `get_wallpapers_with(&options)` |
| Reverse dictionary | `reverse_wallpapers(map)` | `reverseWallpapers(map)` | `reverse_wallpapers(&map)` |
| Filter | `filter_wallpapers(map, keyword=..., source=..., extensions=...)` | `filterWallpapers(map, { keyword, source, extensions })` | `filter_wallpapers(&map, &Filter::new()...)` |
| Export | `export_wallpapers(map, target_dir, mode="copy")` | `exportWallpapers(map, { targetDir, mode })` | `export_wallpapers(&map, target_dir, ExportMode::Copy)` |
| Video thumbnail | `make_video_thumbnail(path, options=None)` | `makeVideoThumbnail(path, options?)` | `make_video_thumbnail(&path, None)` |
| Open workshop page | `open_workshop_item(id)` | `openWorkshopItem(id)` | `open_workshop_item(&id)` |
| Wait for workshop item | `wait_for_workshop_item(id, timeout=300)` | `await waitForWorkshopItem(id, { timeoutSeconds })` | `wait_for_workshop_item(&id, Duration::from_secs(300))` |
| Easter egg | `local_wallpaper_Developer()` | `local_wallpaper_Developer()` | `local_wallpaper_Developer()` |

Full rules (naming, collisions, sorting, errors, options) live in
[`docs/SPEC.md`](docs/SPEC.md).

## Documentation

- [完整中文教程（从零到发布）](docs/TUTORIAL.zh-CN.md)
- [Full English tutorial](docs/TUTORIAL.en.md)
- [Behaviour specification](docs/SPEC.md)

## Platform support

- **Scanning (`get_wallpapers`)**: Windows in v0.1.1. Other platforms raise
  `UnsupportedPlatformError`.
- **Dictionary helpers, thumbnails and workshop polling**: any platform.
- **Video thumbnails** require `ffmpeg` in `PATH` (`ffprobe` is optional and
  falls back to parsing `ffmpeg` output).

## Development

```bash
# Python
pip install -e ./packages/python && pytest packages/python/tests

# JavaScript / TypeScript
cd packages/js && npm install && npm test

# Rust
cd packages/rust && cargo test
```

All bindings are verified against the same fixtures in `shared/fixtures`.
CI runs on Windows and Ubuntu via [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

## Release

```bash
python scripts/release.py                    # check + build only (dry run)
python scripts/release.py --publish --target python
```

See the tutorial for the complete PyPI / npm / crates.io walkthrough.

## License

[MIT](LICENSE) © Zeray
