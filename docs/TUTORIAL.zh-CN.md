# local-wallpapers 从零到发布 · 完整教程

> 面向想把「本机已有壁纸」直接复用到自己项目里的开发者，也面向想维护/发布这个库的贡献者。
> 四个入口：Python、TypeScript / JavaScript、Rust，行为完全一致，规范见 [`SPEC.md`](SPEC.md)。

---

## 目录

1. [项目介绍与支持平台](#1-项目介绍与支持平台)
2. [安装方式](#2-安装方式)
3. [快速开始与返回字典示例](#3-快速开始与返回字典示例)
4. [完整 API 参考](#4-完整-api-参考)
5. [键名规则、重名处理、排序与路径编码](#5-键名规则重名处理排序与路径编码)
6. [视频缩略图与 ffmpeg 安装说明](#6-视频缩略图与-ffmpeg-安装说明)
7. [本地测试与开发](#7-本地测试与开发)
8. [贡献指南](#8-贡献指南)
9. [常见问题 FAQ](#9-常见问题-faq)
10. [发布到 PyPI / npm / crates.io](#10-发布到-pypi--npm--cratesio)
11. [彩蛋：local_wallpaper_Developer](#11-彩蛋local_wallpaper_developer)

---

## 1. 项目介绍与支持平台

`local-wallpapers` 做一件事：**找到本机已经存在的壁纸，返回 `{壁纸名: 绝对路径}` 字典**，
再围绕这个字典提供几个轻量工具：反转、筛选、导出复用、视频缩略图、创意工坊引导。

### 1.1 扫描的五类来源（固定顺序）

| 顺序 | 来源 `source` | 位置 | 说明 |
| --- | --- | --- | --- |
| 1 | `desktop` | 注册表 `HKCU\Control Panel\Desktop` → `Wallpaper` | 当前桌面壁纸，文件不存在则忽略 |
| 2 | `system` | `%SystemRoot%\Web\Wallpaper`（递归） | 只收图片扩展名：`.jpg .jpeg .png .bmp .gif .webp .tif .tiff` |
| 3 | `spotlight` | `%LOCALAPPDATA%\Packages\Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy\LocalState\Assets` | 缓存文件通常没有扩展名，按**文件头魔数**识别 JPEG / PNG / GIF / BMP / WEBP |
| 4 | `workshop` | Steam 的 `steamapps\workshop\content\431960\<条目ID>` | Wallpaper Engine 本地创意工坊条目，读取 `project.json` |
| 5 | `extra` | 调用方通过 `extra_dirs` 传入 | 与 `system` 相同的递归与扩展名规则 |

同一绝对路径只收集一次（Windows 下大小写不敏感），先出现的来源优先。

### 1.2 平台支持

| 能力 | Windows | macOS / Linux |
| --- | --- | --- |
| `get_wallpapers` 扫描 | ✅ v0.1.1 完整实现 | ❌ 抛出 `UnsupportedPlatformError` |
| `reverse_wallpapers` / `filter_wallpapers` / `export_wallpapers` | ✅ | ✅ |
| `make_video_thumbnail` | ✅ | ✅ |
| `open_workshop_item` / `wait_for_workshop_item` | ✅ | ✅（打开链接用系统默认方式） |

### 1.3 设计原则

- **默认只读**：扫描只读文件与注册表，不修改、移动、删除任何壁纸。只有 `export_wallpapers` 会写文件，且只写进你指定的目录。
- **零第三方运行时依赖**：Python 只用标准库，Node 只用内置模块，Rust 核心只依赖 `std`（Windows 注册表读取用轻量的 `windows-sys`）。
- **不硬编码**：所有路径通过注册表、环境变量或调用方传入动态获得，不写死用户名、盘符或绝对路径。
- **行为一致**：四个入口共用 `shared/fixtures` 同一套夹具，跑同一组断言。

---

## 2. 安装方式

### 2.1 Python

```bash
pip install local-wallpapers
```

从源码仓库安装：

```bash
pip install ./packages/python
```

要求 Python ≥ 3.9，无任何运行时依赖。

### 2.2 JavaScript / TypeScript（npm）

```bash
npm install local-wallpapers
```

同一个 npm 包同时提供三种产物，无需选择：

- ESM：`import { getWallpapers } from "local-wallpapers"` → `dist/esm/index.js`
- CommonJS：`const { getWallpapers } = require("local-wallpapers")` → `dist/cjs/index.js`
- 类型声明：`dist/types/index.d.ts`（`package.json` 的 `exports` 已自动映射）

从源码构建：

```bash
cd packages/js
npm install
npm run build     # 产出 dist/esm、dist/cjs、dist/types
```

要求 Node ≥ 18。

### 2.3 Rust（crates.io）

```bash
cargo add local-wallpapers
```

或使用路径依赖：

```toml
[dependencies]
local-wallpapers = { path = "./packages/rust" }
```

- 默认开启 `thumbnail` feature（`make_video_thumbnail`）。只要核心功能可以关闭：

```toml
local-wallpapers = { version = "0.1.1", default-features = false }
```

---

## 3. 快速开始与返回字典示例

### 3.1 Python

```python
from local_wallpapers import get_wallpapers

wallpapers = get_wallpapers()
for name, path in wallpapers.items():
    print(f"{name} -> {path}")
```

输出示例（键按名称升序）：

```python
{
    "Cai Xukun plays basketball（蔡徐坤打篮球）": r"C:\Program Files (x86)\Steam\steamapps\workshop\content\431960\1804980380\我的作品1.mp4",
    "Miku X Teto": r"C:\Program Files (x86)\Steam\steamapps\workshop\content\431960\3461096192\TETOIS_1_waifu2x_2560x1440_MP4.mp4",
    "Win11娘": r"C:\Program Files (x86)\Steam\steamapps\workshop\content\431960\3496438719\Win11 Pro.mp4",
    "img0": r"C:\Windows\Web\Wallpaper\Windows\img0.jpg",
}
```

### 3.2 TypeScript / JavaScript

```ts
import { getWallpapers } from "local-wallpapers";

const wallpapers = getWallpapers(); // Record<string, string>
for (const [name, file] of Object.entries(wallpapers)) {
  console.log(`${name} -> ${file}`);
}
```

CommonJS：

```js
const { getWallpapers } = require("local-wallpapers");
console.log(getWallpapers());
```

### 3.3 Rust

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

仓库里带了可直接运行的示例：

```bash
python packages/python/examples/demo.py
node packages/js/examples/demo.mjs     # 先 npm run build
cargo run --example list --manifest-path packages/rust/Cargo.toml
```

---

## 4. 完整 API 参考

### 4.0 各语言签名对照

| 能力 | Python | TypeScript / JavaScript | Rust |
| --- | --- | --- | --- |
| 扫描 | `get_wallpapers(options=None) -> dict[str, str]` | `getWallpapers(options?) => Record<string, string>` | `get_wallpapers() -> Result<BTreeMap<String, String>, Error>`<br>`get_wallpapers_with(&WallpaperOptions)` |
| 反转 | `reverse_wallpapers(wallpapers) -> dict[str, str]` | `reverseWallpapers(wallpapers) => Record<string, string>` | `reverse_wallpapers(&BTreeMap) -> BTreeMap` |
| 筛选 | `filter_wallpapers(wallpapers, *, keyword=None, source=None, extensions=None, options=None)` | `filterWallpapers(wallpapers, filter?)` | `filter_wallpapers(&map, &Filter)` |
| 导出 | `export_wallpapers(wallpapers, target_dir, mode="copy")` | `exportWallpapers(wallpapers, { targetDir, mode })` | `export_wallpapers(&map, target_dir, ExportMode::Copy)` |
| 缩略图 | `make_video_thumbnail(video_path, options=None) -> str` | `makeVideoThumbnail(videoPath, options?) => string` | `make_video_thumbnail(&path, Option<&ThumbnailOptions>) -> Result<PathBuf, Error>` |
| 打开工坊页面 | `open_workshop_item(item_id)` | `openWorkshopItem(itemId)` | `open_workshop_item(&item_id) -> Result<(), Error>` |
| 等待工坊条目 | `wait_for_workshop_item(item_id, timeout=300, interval=1.0, options=None) -> str` | `await waitForWorkshopItem(itemId, { timeoutSeconds, intervalSeconds, options }) => string` | `wait_for_workshop_item(&id, Duration)`<br>`wait_for_workshop_item_with(&id, timeout, interval, &options)` |
| 工坊链接 | `workshop_url(item_id) -> str` | `workshopUrl(itemId) => string` | `workshop_url(&id) -> Result<String, Error>` |
| 彩蛋 | `local_wallpaper_Developer() -> str` | `local_wallpaper_Developer() => string` | `local_wallpaper_Developer() -> &'static str` |

> 命名约定：Python / Rust 用 `snake_case`，JS / TS 用 `camelCase`；只有彩蛋函数在四种语言里都严格叫 `local_wallpaper_Developer`。

---

### 4.1 `get_wallpapers` / `getWallpapers`

**作用**：扫描本机壁纸，返回 `{壁纸名: 绝对路径}`，按键升序。

**参数（均可选，全部有默认值）**：

| 字段（Python / Rust） | 字段（JS / TS） | 默认值 | 含义 |
| --- | --- | --- | --- |
| `include_desktop` | `includeDesktop` | `true` | 是否扫描当前桌面壁纸 |
| `include_system` | `includeSystem` | `true` | 是否扫描系统壁纸目录 |
| `include_spotlight` | `includeSpotlight` | `true` | 是否扫描 Spotlight 缓存 |
| `include_workshop` | `includeWorkshop` | `true` | 是否扫描 Wallpaper Engine 工坊目录 |
| `extra_dirs` | `extraDirs` | `[]` | 额外扫描的目录列表（递归、按图片扩展名） |
| `desktop_wallpaper` | `desktopWallpaper` | 未设置 | 覆盖当前桌面壁纸路径（便于测试或自定义） |
| `system_dir` | `systemDir` | 未设置 | 覆盖系统壁纸目录 |
| `spotlight_dir` | `spotlightDir` | 未设置 | 覆盖 Spotlight Assets 目录 |
| `workshop_dirs` | `workshopDirs` | `[]` | 覆盖工坊内容目录（`...\workshop\content\431960`） |

Python 示例：

```python
from local_wallpapers import WallpaperOptions, get_wallpapers

# 只要工坊 + 自定义目录
only_workshop = get_wallpapers(
    WallpaperOptions(
        include_desktop=False,
        include_system=False,
        include_spotlight=False,
        extra_dirs=[r"D:\MyWallpapers"],
    )
)
```

JS 示例：

```ts
const onlyWorkshop = getWallpapers({
  includeDesktop: false,
  includeSystem: false,
  includeSpotlight: false,
  extraDirs: ["D:/MyWallpapers"],
});
```

Rust 示例：

```rust
use local_wallpapers::{get_wallpapers_with, WallpaperOptions};

let options = WallpaperOptions {
    include_desktop: false,
    include_system: false,
    include_spotlight: false,
    extra_dirs: vec![r"D:\MyWallpapers".into()],
    ..Default::default()
};
let only_workshop = get_wallpapers_with(&options)?;
```

**返回值**：`{壁纸名: 绝对路径}`，键升序（Unicode 码点顺序），路径使用本机原生分隔符的绝对路径。

**异常 / 错误**：

| 语言 | 错误 |
| --- | --- |
| Python | 非 Windows 抛出 `UnsupportedPlatformError` |
| JS / TS | 非 Windows 抛出 `UnsupportedPlatformError` |
| Rust | 非 Windows 返回 `Err(Error::UnsupportedPlatform(..))` |

目录不存在或不可读会被静默跳过，不算错误。

**工坊条目的主文件规则**：

- `project.json` 里 `type == "video"`：主文件是 `<条目目录>/<file>`（如 `夏目终.mp4`）；若不存在则退回预览图。
- 其他类型（`scene`、`web`、`application` 等）：主文件是预览图（`preview` 字段，缺省 `preview.jpg`）；若不存在则退回 `<file>`。
- 两者都不存在则跳过该条目。
- 条目名：优先 `title`（去除首尾空白后非空）；否则 `file` 的文件名去扩展名；否则主文件的文件名去扩展名；否则条目目录名。

---

### 4.2 `reverse_wallpapers` / `reverseWallpapers`

**作用**：把 `{名: 路径}` 反转为 `{路径: 名}`。

- 输出按键（即原路径）升序。
- 路径按原样使用，不做规范化。
- 多个名字指向同一路径时，**保留按名称排序最靠前的那个**，后面的被忽略，不会静默覆盖。

```python
from local_wallpapers import reverse_wallpapers

reverse_wallpapers({"b": "p1", "a": "p1", "c": "p2"})
# {"p1": "a", "p2": "c"}
```

```rust
let reversed = reverse_wallpapers(&wallpapers); // BTreeMap<String, String>
```

---

### 4.3 `filter_wallpapers` / `filterWallpapers`

**作用**：按条件筛选壁纸字典，条件之间是「且」的关系；所有条件都不传时返回按键排序的副本。

| 条件 | Python 关键字参数 | JS / TS 字段 | Rust `Filter` 方法 | 说明 |
| --- | --- | --- | --- | --- |
| 关键词 | `keyword` | `keyword` | `.keyword("猫")` | 对**名称**或**路径**做大小写不敏感的子串匹配 |
| 来源 | `source` | `source` | `.source("workshop")` | `desktop` / `system` / `spotlight` / `workshop` / `extra`；非法值报错 |
| 扩展名 | `extensions` | `extensions` | `.extensions(["mp4"])` | 可传字符串或列表，前导点可省略，大小写不敏感 |
| 目录覆盖 | `options` | `options` | `.options(&opts)` | 用于判定 `source` 的目录来源（测试时可指向夹具） |

**来源判定规则**：路径等于解析出的桌面壁纸 → `desktop`；位于系统壁纸目录下 → `system`；位于 Spotlight 目录下 → `spotlight`；位于任一工坊目录下 → `workshop`；其余 → `extra`。

Python 示例：

```python
from local_wallpapers import filter_wallpapers, get_wallpapers

wallpapers = get_wallpapers()
videos = filter_wallpapers(wallpapers, source="workshop", extensions=["mp4"])
cats = filter_wallpapers(wallpapers, keyword="猫")
```

JS 示例：

```ts
const videos = filterWallpapers(wallpapers, { source: "workshop", extensions: "mp4" });
```

Rust 示例：

```rust
use local_wallpapers::{filter_wallpapers, Filter};

let videos = filter_wallpapers(&wallpapers, &Filter::new().source("workshop").extensions(["mp4"]))?;
```

**异常**：未知 `source` 时 Python / JS 抛 `WallpaperError`，Rust 返回 `Err(Error::InvalidArgument(..))`。

---

### 4.4 `export_wallpapers` / `exportWallpapers`

**作用**：把本地已有壁纸复制或硬链接到指定目录，实现「轻松复用」。

- `mode`：`copy`（默认）或 `hardlink`；其他值报错。
- 目标目录不存在会自动递归创建。
- 目标文件名默认用源文件名；同一次调用里若多个条目文件名相同，依次改名为 `<stem>_2<ext>`、`<stem>_3<ext>`……
- **目标文件已存在则跳过、不覆盖**，被跳过的条目不会出现在返回字典里。
- 源文件不存在会报错（`WallpaperError` / `Error::Other`）。
- `hardlink` 遇到跨盘（`EXDEV` / `ERROR_NOT_SAME_DEVICE`）时自动回退为拷贝；其他失败报错。
- 返回 `{名: 目标路径}`，按键升序，只包含本次新写入的条目。

Python：

```python
from local_wallpapers import export_wallpapers

exported = export_wallpapers(wallpapers, r"./my_wallpapers", mode="copy")
# {"img0": "...\\my_wallpapers\\img0.jpg", ...}
```

JS / TS：

```ts
const exported = exportWallpapers(wallpapers, { targetDir: "./my_wallpapers", mode: "copy" });
```

Rust：

```rust
use local_wallpapers::{export_wallpapers, ExportMode};

let exported = export_wallpapers(&wallpapers, "./my_wallpapers", ExportMode::Copy)?;
```

---

### 4.5 `make_video_thumbnail` / `makeVideoThumbnail`

**作用**：调用系统 `ffmpeg`（`ffprobe` 可选），为视频生成一张 JPG 缩略图，返回输出文件的绝对路径。

**参数**：

| 字段（Python / Rust） | 字段（JS / TS） | 默认值 | 含义 |
| --- | --- | --- | --- |
| `output_path` | `outputPath` | `<视频目录>/<视频名>.thumbnail.jpg` | 输出 JPG 路径 |
| `overwrite` | `overwrite` | `false` | 是否允许覆盖已存在的输出文件 |
| `ffmpeg_path` | `ffmpegPath` | `PATH` 中的 `ffmpeg` | ffmpeg 可执行文件 |
| `ffprobe_path` | `ffprobePath` | `PATH` 中的 `ffprobe`（可缺失） | 可选；缺失或失败时回退用 `ffmpeg` 解析时长 |

**行为**：

1. 视频不存在、视频损坏、缺少 `ffmpeg` → 报错（`ThumbnailError` / `Error::Thumbnail`）；`ffprobe` 缺失或失败不算错误。
2. 用 `ffprobe` 读取时长；`ffprobe` 不可用或失败时从 `ffmpeg -i` 的 `Duration:` 行解析；时长无效或 ≤ 0 → 报错。
3. 截帧时间点：时长 `< 1s` 取第 `0` 秒；否则取 `min(时长 × 10%, 5s)`。
4. 输出文件已存在且 `overwrite=false` → 报错；输出目录不存在会自动创建。
5. 实际执行：
   `ffmpeg -nostdin -hide_banner -loglevel error -y -ss <时间点> -i <视频> -frames:v 1 -q:v 2 <输出>`
   （时间点保留 3 位小数）。
6. 时间点 > 0 时若失败，会在第 0 秒重试一次；仍失败则清理残留文件并报错。
7. 每次 `ffmpeg` / `ffprobe` 调用有 120 秒超时；输出文件会校验 JPEG 魔数（`FF D8 FF`），空文件、非 JPEG 或超时同样视为失败并清理残留。
8. 返回输出 JPG 的绝对路径。

Python：

```python
from local_wallpapers import ThumbnailOptions, make_video_thumbnail

thumb = make_video_thumbnail(r"C:\...\夏目终.mp4")
thumb = make_video_thumbnail(
    r"C:\...\夏目终.mp4",
    ThumbnailOptions(output_path=r"./thumbs/xm.jpg", overwrite=True),
)
```

JS / TS：

```ts
const thumb = makeVideoThumbnail("./夏目终.mp4", { outputPath: "./thumbs/xm.jpg" });
```

Rust：

```rust
use local_wallpapers::{make_video_thumbnail, ThumbnailOptions};

let thumb = make_video_thumbnail("./夏目终.mp4", None)?;
let options = ThumbnailOptions { overwrite: true, ..Default::default() };
let thumb = make_video_thumbnail("./夏目终.mp4", Some(&options))?;
```

---

### 4.6 创意工坊引导：`open_workshop_item` / `wait_for_workshop_item`

设计思路：**登录和下载交给官方 Steam 客户端**，库只负责「打开页面」和「等本地出现条目」，不读取、不保存任何账号凭据。

- `item_id` 必须是纯 ASCII 数字字符串，否则报错（`WallpaperError` / `Error::InvalidArgument`）。
- `workshop_url(item_id)` 返回 `steam://url/CommunityFilePage/<item_id>`。
- `open_workshop_item(item_id)` 用系统默认方式打开该链接（Windows `cmd /c start`，macOS `open`，Linux `xdg-open`）。
- `wait_for_workshop_item(...)` 轮询所有工坊目录，找到 `<dir>/<item_id>/project.json` 就返回条目目录的绝对路径；超时抛出 `WorkshopTimeoutError`（Rust：`Error::WorkshopTimeout`）；完全找不到工坊目录则直接报配置错误。`timeout <= 0` 时只检查一次。

Python：

```python
from local_wallpapers import open_workshop_item, wait_for_workshop_item

open_workshop_item("1970533228")                     # 唤起 Steam 订阅页
path = wait_for_workshop_item("1970533228", timeout=300, interval=1.0)
```

JS / TS（异步）：

```ts
import { openWorkshopItem, waitForWorkshopItem } from "local-wallpapers";

openWorkshopItem("1970533228");
const path = await waitForWorkshopItem("1970533228", { timeoutSeconds: 300, intervalSeconds: 1 });
```

Rust：

```rust
use std::time::Duration;
use local_wallpapers::{open_workshop_item, wait_for_workshop_item};

open_workshop_item("1970533228")?;
let path = wait_for_workshop_item("1970533228", Duration::from_secs(300))?;
```

---

### 4.7 错误类型

| 错误 | Python | JS / TS | Rust `Error` 变体 | 触发场景 |
| --- | --- | --- | --- | --- |
| 基类 | `WallpaperError` | `WallpaperError` | — | 参数非法、导出缺文件等 |
| 平台不支持 | `UnsupportedPlatformError` | `UnsupportedPlatformError` | `UnsupportedPlatform(String)` | 非 Windows 调用扫描 |
| 缩略图失败 | `ThumbnailError` | `ThumbnailError` | `Thumbnail(String)` | 缺 ffmpeg、视频损坏、输出已存在等 |
| 等待工坊超时 | `WorkshopTimeoutError` | `WorkshopTimeoutError` | `WorkshopTimeout(String)` | 超时仍未出现 `project.json` |
| 参数非法 | `WallpaperError` | `WallpaperError` | `InvalidArgument(String)` | 未知 source / 非法 item_id |
| IO / 其他 | `WallpaperError` | `WallpaperError` | `Io` / `Other(String)` | 导出失败、缺少源文件 |

Python 的三种子错误都继承 `WallpaperError`，可以统一 `except WallpaperError`；Rust 的 `Error` 实现了 `Display` 与 `std::error::Error`。

---

## 5. 键名规则、重名处理、排序与路径编码

### 5.1 基础名

- 桌面 / 系统 / Spotlight / 额外目录：**文件名去掉最后一个扩展名**（`img0.jpg` → `img0`；Spotlight 无扩展名文件直接用文件名）。
- 工坊条目：`title` → `file` 文件名去扩展名 → 主文件名去扩展名 → 条目目录名（见 4.1）。

### 5.2 重名处理

基础名已被占用时，依次尝试：

1. `名称 (父目录名)`
2. `名称 (父目录名) 2`
3. `名称 (父目录名) 3` ……

父目录名是**直接包含该文件的目录名**。例如：

```text
system/Themes/img0.jpg    → "img0"
system/Windows/img0.jpg   → "img0 (Windows)"
workshop/.../2000000001/  → "img0 (2000000001)"   # 标题也是 img0
```

### 5.3 排序与稳定性

- 结果按键升序（Unicode 码点顺序；JS 对象对纯数字键会按 JS 规范重排，其余键保持插入顺序）。
- 目录遍历在每个层级按名称升序（目录与文件一起排序），工坊条目按目录名升序。
- 同一套输入在任何语言、任何一次运行中产出相同字典。

### 5.4 路径与编码

- 返回的路径是**绝对路径**，使用本机原生分隔符（Windows 为 `\`），不做符号链接解析。
- 路径按 UTF-8 字符串返回（Rust 用 `to_string_lossy` 兜底），中文、日文、emoji 标题均原样保留。
- Windows 上路径去重与来源判定大小写不敏感；其他平台按字面比较。
- 返回值始终是 UTF-8 文本：Python `str`、JS `string`、Rust `String`。

---

## 6. 视频缩略图与 ffmpeg 安装说明

为什么调用 `ffmpeg` 命令行而不是绑定原生媒体库？

- 三种语言行为完全一致，不引入大型原生依赖，不拖累核心扫描。
- 用户只需保证 `PATH` 里有 `ffmpeg`（`ffprobe` 可选，缺失时自动回退解析时长）。

### 6.1 安装 ffmpeg

**Windows**

```powershell
winget install Gyan.FFmpeg
# 或者：scoop install ffmpeg / choco install ffmpeg
```

也可以到 ffmpeg 官网或 GitHub 发布页下载压缩包，解压后把 `bin` 目录加入 `PATH`。

**macOS**

```bash
brew install ffmpeg
```

**Linux（Debian / Ubuntu）**

```bash
sudo apt-get update && sudo apt-get install -y ffmpeg
```

验证：

```bash
ffmpeg -version
ffprobe -version
```

### 6.2 没有 ffmpeg 怎么办

- 核心扫描、反转、筛选、导出**完全不需要** ffmpeg。
- Rust 可以用 `default-features = false` 彻底去掉缩略图模块。
- 也可以不装到 `PATH`，通过 `ffmpeg_path` / `ffprobe_path` 显式指定可执行文件路径（`ffprobe_path` 可选）。

### 6.3 时间点选择策略

- 默认取视频时长的 10%，最多 5 秒，避免片头黑帧又不会越界。
- 短视频（`< 1s`）回退到第 0 秒。
- 若在 10% 时间点截帧失败（例如时间点恰好落在损坏区域），自动在第 0 秒重试一次。

---

## 7. 本地测试与开发

### 7.1 仓库结构

```text
local-wallpapers/
├─ README.md / README.en.md
├─ LICENSE
├─ docs/
│  ├─ SPEC.md                  # 行为规范（唯一事实来源）
│  ├─ TUTORIAL.zh-CN.md        # 本教程
│  └─ TUTORIAL.en.md           # 英文教程
├─ packages/
│  ├─ python/                  # pip install local-wallpapers
│  ├─ js/                      # npm install local-wallpapers（ESM + CJS + 类型）
│  └─ rust/                    # cargo add local-wallpapers（thumbnail feature）
├─ shared/fixtures/            # 四语言共享夹具 + expected.json
├─ scripts/
│  ├─ release.py               # 跨平台发布脚本（默认 dry-run）
│  └─ release.ps1              # PowerShell 包装
└─ .github/workflows/
   ├─ ci.yml
   └─ publish.yml
```

### 7.2 运行测试

```bash
# Python
pip install -e ./packages/python
pip install pytest
pytest packages/python/tests

# JavaScript / TypeScript（先构建再跑 node:test）
cd packages/js
npm install
npm test

# Rust
cd packages/rust
cargo test
```

### 7.3 共享夹具说明

`shared/fixtures/root/` 模拟一台机器的壁纸布局：

- `desktop/current.jpg`：当前桌面壁纸
- `system/`：系统目录，包含同目录重名（`forest.jpg` / `forest.png`）、跨目录重名（`Themes/img0.jpg`、`Windows/img0.jpg`）以及非图片文件
- `spotlight/Assets/`：无扩展名的 JPEG / PNG / GIF 缓存文件 + 必须被忽略的文本文件
- `workshop/431960/`：视频、场景、网页三类工坊条目，含缺 `title`、重复 `title`、缺 `project.json` 的边界情况
- `extra/`：额外目录（jpg + webp）

`shared/fixtures/expected.json` 是期望输出（路径相对于 `shared/fixtures/`）。各语言测试用以下配置跑扫描并逐项比对：

```text
desktop_wallpaper = root/desktop/current.jpg
system_dir        = root/system
spotlight_dir     = root/spotlight/Assets
workshop_dirs     = [root/workshop/431960]
extra_dirs        = [root/extra]
```

### 7.4 新增夹具的步骤

1. 先改 `docs/SPEC.md` 明确新行为。
2. 在 `shared/fixtures/root/` 添加文件并更新 `expected.json`。
3. 四个语言各补一条断言（参考现有测试）。

---

## 8. 贡献指南

- **规范先行**：任何行为变更先改 `docs/SPEC.md`，再同步四个实现。
- **四语言对齐**：新功能/新选项要在 Python、TS/JS、Rust 同时落地，命名遵守各语言习惯（彩蛋函数除外）。
- **不加运行时依赖**：保持核心零依赖；确需依赖请先开 issue 讨论。
- **只读原则**：除 `export_wallpapers` 与 `make_video_thumbnail` 外不得写文件。
- **提交前**跑完三种语言的测试，并在 PR 描述里注明是否更新了夹具。

---

## 9. 常见问题 FAQ

**Q1：为什么扫不到 Wallpaper Engine 的壁纸？**
确认 Steam 安装在默认位置或已写入注册表，并且 `steamapps\workshop\content\431960` 存在。也可以显式传 `workshop_dirs`。注意工坊条目必须先通过 Steam 下载到本地才会被扫描到。

**Q2：为什么 `get_wallpapers()` 在 macOS / Linux 报 `UnsupportedPlatformError`？**
v0.1.1 的扫描只实现了 Windows。反转、筛选、导出、缩略图、工坊轮询在任意平台都可用。

**Q3：缩略图报 `ffmpeg not found in PATH`？**
安装 ffmpeg 并确保 `ffmpeg` 在 `PATH` 中（`ffprobe` 可选，缺失时会自动回退用 `ffmpeg` 解析时长），或者通过 `ffmpeg_path` / `ffprobe_path` 指定完整路径。

**Q4：桌面壁纸和系统壁纸同名怎么办？**
同一路径只收集一次（桌面优先）；不同路径同名时自动追加父目录名区分，见 5.2。

**Q5：scene / web 类型的工坊壁纸返回的路径为什么是 jpg？**
这两类壁纸没有单一媒体文件，库返回它们的预览图（`preview`）作为代表路径；视频类型返回视频文件本身。

**Q6：`export_wallpapers` 会不会覆盖我已有的文件？**
不会。目标目录里已存在的同名文件会被跳过且不出现在返回字典中；同一次调用内的重名会自动改名为 `_2`、`_3`。

**Q7：硬链接和拷贝怎么选？**
同一分区想省空间用 `hardlink`；跨分区会自动回退为拷贝。修改硬链接文件会影响原文件，不想要这种联动就选 `copy`。

**Q8：为什么返回的键里有 `(Nature)`、`(Windows)` 这样的后缀？**
表示发生了重名，括号里是直接父目录名，用于保证字典键唯一。

**Q9：`local_wallpaper_Developer()` 是什么？**
见下一节彩蛋。

---

## 10. 发布到 PyPI / npm / crates.io

### 10.1 版本号规范

采用语义化版本 `MAJOR.MINOR.PATCH`：

- `PATCH`：修 bug、改文档；
- `MINOR`：向后兼容地新增 API 或选项；
- `MAJOR`：破坏性变更。

发版时**必须同步**以下位置：

| 位置 | 字段 |
| --- | --- |
| `packages/python/pyproject.toml` | `version` |
| `packages/python/src/local_wallpapers/__init__.py` | `__version__` |
| `packages/js/package.json` | `version` |
| `packages/js/src/index.ts` | `version` |
| `packages/rust/Cargo.toml` | `version` |
| `packages/rust/src/lib.rs` | `VERSION` |

### 10.2 发布到 PyPI（Python）

```bash
python -m pip install build twine
python -m build packages/python            # 生成 sdist 与 wheel 到 packages/python/dist
python -m twine check packages/python/dist/*
```

先发布到 TestPyPI 验证：

```bash
python -m twine upload --repository testpypi packages/python/dist/*
# 在全新虚拟环境里验证
pip install --index-url https://test.pypi.org/simple/ --extra-index-url https://pypi.org/simple/ local-wallpapers
```

确认无误后发布正式版：

```bash
python -m twine upload packages/python/dist/*
```

凭据使用 PyPI API Token：用户名固定 `__token__`，密码为 `pypi-...`（通过 `TWINE_USERNAME` / `TWINE_PASSWORD` 环境变量传入）。

**Trusted Publishing（推荐）**：在 PyPI 项目的 Publishing 设置里添加 GitHub Actions 信任发布者（仓库 + 工作流 `publish.yml` + 环境 `pypi`），之后打 tag 自动发布，无需保存 Token。

### 10.3 发布到 npm（TypeScript / JavaScript）

```bash
cd packages/js
npm install
npm test
npm pack --dry-run          # 检查将被打包的文件（只应包含 dist 与元数据）
npm login                   # 或使用 NODE_AUTH_TOKEN / Granular Access Token
npm publish --access public
```

要点：

- `package.json` 的 `files` 只包含 `dist`，`prepublishOnly` 会自动重新构建。
- 首次发布前确认包名可用：`npm view local-wallpapers`（404 表示未占用）。
- 在 npm 账号开启 2FA 时，CI 使用 Automation / Granular Token（`NPM_TOKEN`）。

### 10.4 发布到 crates.io（Rust）

```bash
cd packages/rust
cargo test
cargo package --allow-dirty   # 本地打包校验（会重新编译验证）
cargo publish                 # 首次需要 cargo login 或设置 CARGO_REGISTRY_TOKEN
```

要点：

- 确认 `crates.io` 上包名可用。
- `Cargo.toml` 中 `license`、`description`、`readme` 已填写；仓库地址确定后建议补上 `repository` 与 `documentation` 字段。
- 发布后版本号不可覆盖，只能发布新版本（`cargo yank` 可撤回）。

### 10.5 一键发布脚本

仓库根目录提供跨平台脚本 `scripts/release.py`（Windows 下可用 `scripts/release.ps1` 包装）：

```bash
# 默认 dry-run：跑检查 + 构建 + 校验，不上传
python scripts/release.py
python scripts/release.py --target python      # 只检查/构建 Python
python scripts/release.py --target js          # 只检查/构建 JS
python scripts/release.py --target rust        # 只检查/打包 Rust

# 真正上传：必须显式加 --publish
python scripts/release.py --publish --target python
python scripts/release.py --publish --target js
python scripts/release.py --publish --target rust
python scripts/release.py --publish --target all
```

凭据全部从环境变量读取，脚本不保存任何 Token：

| 目标 | 环境变量 |
| --- | --- |
| PyPI | `TWINE_USERNAME`（通常为 `__token__`）、`TWINE_PASSWORD` |
| npm | `NODE_AUTH_TOKEN` |
| crates.io | `CARGO_REGISTRY_TOKEN` |

PowerShell 示例：

```powershell
$env:TWINE_USERNAME = "__token__"
$env:TWINE_PASSWORD = "pypi-..."
python scripts/release.py --publish --target python
```

### 10.6 GitHub Actions 自动发布

`.github/workflows/publish.yml` 在推送 `v*` 标签时触发，依次发布三个渠道：

```bash
git tag v0.1.1
git push origin v0.1.1
```

需要在 GitHub 仓库配置：

- Secrets：`NPM_TOKEN`、`CARGO_REGISTRY_TOKEN`
- Environments：`pypi`（配置 PyPI Trusted Publishing）、`npm`、`crates`（可选，用于发布审批）

`.github/workflows/ci.yml` 则在每次 push / PR 时在 Windows 与 Ubuntu 上跑完三种语言的测试。

---

## 11. 彩蛋：local_wallpaper_Developer

在教程末尾放一个轻松的小彩蛋：四种语言都导出了同名函数 `local_wallpaper_Developer`，调用后打印作者信息并返回同一段字符串。

### 11.1 调用方式

Python：

```python
from local_wallpapers import local_wallpaper_Developer

local_wallpaper_Developer()
```

TypeScript / JavaScript：

```ts
import { local_wallpaper_Developer } from "local-wallpapers";

local_wallpaper_Developer();
```

Rust：

```rust
use local_wallpapers::local_wallpaper_Developer;

local_wallpaper_Developer();
```

### 11.2 预期输出

```text
作者:Zeray
github项目地址:https://github.com/Zeray-World/local-wallpapers-lib
```

- 返回值为字符串 `"作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib"`（末尾没有换行），便于测试捕获与比对。
- 它**不影响任何核心功能**：不读写文件、不联网、不改变任何状态，只是打印两行文字。
- 函数名严格保留 `local_wallpaper_Developer`（Rust 侧用 `#[allow(non_snake_case)]`），不为了命名风格改掉这个小彩蛋。

---

*Happy wallpaper hunting!* 🎉
