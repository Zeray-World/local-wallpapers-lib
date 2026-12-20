"""演示 local-wallpapers 的核心 API。"""
from local_wallpapers import (
    filter_wallpapers,
    get_wallpapers,
    local_wallpaper_Developer,
    reverse_wallpapers,
)


def main() -> None:
    wallpapers = get_wallpapers()
    print(f"共找到 {len(wallpapers)} 张壁纸：")
    for name, path in wallpapers.items():
        print(f"{name} -> {path}")

    print(f"反向字典条目数: {len(reverse_wallpapers(wallpapers))}")
    videos = filter_wallpapers(wallpapers, extensions=["mp4"])
    print(f"其中 mp4 视频壁纸: {len(videos)} 张")
    local_wallpaper_Developer()


if __name__ == "__main__":
    main()
