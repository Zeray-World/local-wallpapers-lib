# local-wallpapers (Rust)

Scan wallpapers that already exist on this machine and get a
`{name: absolute_path}` dictionary. See the repository root README and
`docs/SPEC.md` for the full documentation.

```rust
use local_wallpapers::{get_wallpapers, local_wallpaper_Developer};

fn main() -> Result<(), local_wallpapers::Error> {
    let wallpapers = get_wallpapers()?;
    for (name, path) in &wallpapers {
        println!("{name} -> {path}");
    }
    local_wallpaper_Developer();
    Ok(())
}
```

- Results are returned as `BTreeMap<String, String>` (sorted by key).
- `thumbnail` feature (enabled by default) adds `make_video_thumbnail`,
  which needs `ffmpeg` in `PATH` (`ffprobe` is optional).
- Windows scanning in v0.1.2; helpers work on any platform.
