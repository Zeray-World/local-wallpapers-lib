# local-wallpapers

> **找到本机已经存在的壁纸，一次调用返回 `{壁纸名: 绝对路径}` 字典：自动汇总当前桌面壁纸、Windows 系统壁纸、Spotlight 缓存与 Wallpaper Engine 本地工坊条目，支持反向、筛选、导出复用、视频缩略图与创意工坊引导；Python / Rust / TypeScript / JavaScript 四个入口行为完全一致，核心零运行时依赖。**

![Python](https://img.shields.io/badge/Python-3.9%2B-blue?logo=python&logoColor=white)
![Node.js](https://img.shields.io/badge/Node.js-18%2B-339933?logo=nodedotjs&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-1.79%2B-orange?logo=rust&logoColor=white)
![Platform](https://img.shields.io/badge/Platform-Windows-2563eb?logo=windows&logoColor=white)
![Dependencies](https://img.shields.io/badge/Runtime%20Deps-zero-success)
![License](https://img.shields.io/badge/License-MIT-green)

[English README](README.en.md)

```python
from local_wallpapers import get_wallpapers

print(get_wallpapers())
# {"img0": "C:\\Windows\\Web\\Wallpaper\\Windows\\img0.jpg", ...}
```

## 这是什么

如果你装了 Wallpaper Engine，或者喜欢 Windows Spotlight 的每日壁纸，本机其实已经躺着几十张好壁纸——但它们散落在注册表、系统目录、Spotlight 缓存和 Steam 工坊目录里。`local-wallpapers` 把它们收拢成一个整洁的字典，让你的应用、脚本或游戏工具直接复用，不用再自己翻文件系统。

一次 `get_wallpapers()` 会按固定顺序扫描五类来源：

- **当前桌面壁纸**：注册表 `HKCU\Control Panel\Desktop` → `Wallpaper`；
- **系统壁纸目录**：`%SystemRoot%\Web\Wallpaper` 递归扫描图片；
- **Spotlight 缓存**：`ContentDeliveryManager` 的 `Assets` 目录，文件通常没有扩展名，按文件头魔数识别 JPEG / PNG / GIF / BMP / WEBP；
- **Wallpaper Engine 工坊**：Steam 应用 `431960` 的 `steamapps\workshop\content\431960\<条目ID>`，读取 `project.json` 的标题、类型、主文件与预览图；
- **额外目录**：调用方通过 `extra_dirs` 传入，递归规则与系统目录一致。

扫描默认只读，不修改、移动或删除任何壁纸；只有 `export_wallpapers` 会写文件，且只写进你指定的目录。

## 功能特性

- **一次调用，一个字典**：返回 `{壁纸名: 绝对路径}`，按键升序、按路径去重、结果跨语言跨运行稳定可复现。
- **重名自动区分**：键名优先取 `project.json` 的 `title` 或文件名去扩展名；冲突时追加父目录名，仍冲突再追加序号，如 `img0 (Windows)`、`forest (Nature)`。
- **反转字典**：`reverse_wallpapers` 把 `{名: 路径}` 反转为 `{路径: 名}`，路径重复时保留排序最靠前的名字。
- **筛选**：按关键词（匹配名称或路径）、来源（`desktop` / `system` / `spotlight` / `workshop` / `extra`）与扩展名组合筛选。
- **导出复用**：`export_wallpapers` 把已有壁纸复制或硬链接到你自己的目录，目标已存在则跳过不覆盖，同名自动改名为 `_2`、`_3`。
- **视频缩略图**：`make_video_thumbnail` 调用系统 `ffmpeg`（`ffprobe` 可选，缺失时自动回退解析），默认取视频时长 10%（最多 5 秒）生成 JPG，短视频回退第 0 秒；带 120 秒超时、JPEG 魔数校验、失败自动重试与残留清理。
- **工坊引导模式**：`open_workshop_item` 唤起 Steam 官方订阅页，`wait_for_workshop_item` 轮询本地目录等待下载完成；登录与下载始终交给官方客户端，库本身不碰任何凭据。
- **四语言一份规范**：Python、TypeScript、JavaScript（ESM + CJS + 类型声明）与 Rust 共用 `shared/fixtures` 同一套夹具与同一组断言。
- **边界输入有明确报错**：空路径、`None` / `null`、非法超时等一律抛出带说明的参数错误，不会把文件写进当前目录或陷入死循环。
- **彩蛋**：`local_wallpaper_Developer()`，四种语言同名导出，调用后打印作者与项目地址。

## 安装

| 语言 | 命令 |
| --- | --- |
| Python | `pip install local-wallpapers` |
| JavaScript / TypeScript | `npm install local-wallpapers` |
| Rust | `cargo add local-wallpapers` |

从源码安装：

```bash
pip install ./packages/python
(cd packages/js && npm install && npm run build)
# Rust: local-wallpapers = { path = "./packages/rust" }
```

## 快速开始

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
print(len(wallpapers), "张壁纸")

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

CommonJS 同样可用：`const { getWallpapers } = require("local-wallpapers");`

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

## API 总览

| 能力 | Python | TypeScript / JavaScript | Rust |
| --- | --- | --- | --- |
| 扫描壁纸 | `get_wallpapers(options=None)` | `getWallpapers(options?)` | `get_wallpapers()` / `get_wallpapers_with(&options)` |
| 反转字典 | `reverse_wallpapers(map)` | `reverseWallpapers(map)` | `reverse_wallpapers(&map)` |
| 筛选 | `filter_wallpapers(map, keyword=..., source=..., extensions=...)` | `filterWallpapers(map, { keyword, source, extensions })` | `filter_wallpapers(&map, &Filter::new()...)` |
| 导出复用 | `export_wallpapers(map, target_dir, mode="copy")` | `exportWallpapers(map, { targetDir, mode })` | `export_wallpapers(&map, target_dir, ExportMode::Copy)` |
| 视频缩略图 | `make_video_thumbnail(path, options=None)` | `makeVideoThumbnail(path, options?)` | `make_video_thumbnail(&path, None)` |
| 打开工坊页面 | `open_workshop_item(id)` | `openWorkshopItem(id)` | `open_workshop_item(&id)` |
| 等待工坊条目 | `wait_for_workshop_item(id, timeout=300)` | `await waitForWorkshopItem(id, { timeoutSeconds })` | `wait_for_workshop_item(&id, Duration::from_secs(300))` |
| 彩蛋 | `local_wallpaper_Developer()` | `local_wallpaper_Developer()` | `local_wallpaper_Developer()` |

完整规则（命名、重名处理、排序、错误、配置项）见 [`docs/SPEC.md`](docs/SPEC.md)。

## 文档

- [完整中文教程（从零到发布）](docs/TUTORIAL.zh-CN.md)
- [Full English tutorial](docs/TUTORIAL.en.md)
- [行为规范 SPEC](docs/SPEC.md)
- [English README](README.en.md)

## 平台支持

- **扫描（`get_wallpapers`）**：v0.1.1 仅实现 Windows，其他平台抛出 `UnsupportedPlatformError`。
- **字典辅助函数、缩略图、工坊轮询**：任意平台可用。
- **视频缩略图**需要 `PATH` 中有 `ffmpeg`（`ffprobe` 可选，缺失时自动回退用 `ffmpeg` 解析时长）。

## 本地开发

```bash
# Python
pip install -e ./packages/python && pytest packages/python/tests

# JavaScript / TypeScript
cd packages/js && npm install && npm test

# Rust
cd packages/rust && cargo test
```

所有语言都用 `shared/fixtures` 里的同一套夹具做一致性验证。CI 通过 [`.github/workflows/ci.yml`](.github/workflows/ci.yml) 在 Windows 与 Ubuntu 上运行。

## 发布

```bash
python scripts/release.py                    # 只检查 + 构建，不上传
python scripts/release.py --publish --target python
```

PyPI / npm / crates.io 的完整发布步骤见教程第 10 章。

## 许可证

[MIT](LICENSE) © Zeray
