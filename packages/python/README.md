# local-wallpapers (Python)

Scan wallpapers that already exist on this machine and get a
`{name: absolute_path}` dictionary. See the repository root README and
`docs/SPEC.md` for the full documentation.

```python
from local_wallpapers import get_wallpapers

for name, path in get_wallpapers().items():
    print(name, path)
```

- Zero third-party runtime dependencies.
- Windows scanning in v0.1.1; helpers work on any platform.
- `make_video_thumbnail` needs `ffmpeg` in `PATH` (`ffprobe` is optional).
