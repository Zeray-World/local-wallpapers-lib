"""核心 API 测试：扫描、反向、筛选、导出与彩蛋。"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

import pytest

from local_wallpapers import (
    WallpaperError,
    WallpaperOptions,
    export_wallpapers,
    filter_wallpapers,
    get_wallpapers,
    local_wallpaper_Developer,
    reverse_wallpapers,
)

FIXTURES = Path(__file__).resolve().parents[3] / "shared" / "fixtures"
WINDOWS_ONLY = pytest.mark.skipif(
    sys.platform != "win32", reason="get_wallpapers 在 v0.1.1 仅实现 Windows"
)


def fixture_options(**overrides) -> WallpaperOptions:
    options = WallpaperOptions(
        desktop_wallpaper=str(FIXTURES / "root" / "desktop" / "current.jpg"),
        system_dir=str(FIXTURES / "root" / "system"),
        spotlight_dir=str(FIXTURES / "root" / "spotlight" / "Assets"),
        workshop_dirs=[str(FIXTURES / "root" / "workshop" / "431960")],
        extra_dirs=[str(FIXTURES / "root" / "extra")],
    )
    for key, value in overrides.items():
        setattr(options, key, value)
    return options


def expected_map() -> dict:
    data = json.loads((FIXTURES / "expected.json").read_text(encoding="utf-8"))
    return {name: str(FIXTURES.joinpath(*rel.split("/"))) for name, rel in data.items()}


@WINDOWS_ONLY
def test_fixture_scan_matches_expected():
    result = get_wallpapers(fixture_options())
    assert result == expected_map()
    assert list(result) == sorted(result)


@WINDOWS_ONLY
def test_same_path_is_collected_once():
    desktop = str(FIXTURES / "root" / "system" / "Windows" / "img0.jpg")
    result = get_wallpapers(fixture_options(desktop_wallpaper=desktop))
    assert result["img0"] == os.path.abspath(desktop)
    assert result["img0 (Themes)"] == str(FIXTURES / "root" / "system" / "Themes" / "img0.jpg")
    assert "img0 (Windows)" not in result
    # 桌面壁纸与系统目录里的同一文件只收集一次
    assert len(result) == len(expected_map()) - 1


@WINDOWS_ONLY
def test_sources_can_be_disabled():
    options = fixture_options(
        include_desktop=False,
        include_system=False,
        include_spotlight=False,
        include_workshop=False,
    )
    assert set(get_wallpapers(options)) == {"city", "mountain"}

    empty = fixture_options(
        include_desktop=False,
        include_system=False,
        include_spotlight=False,
        include_workshop=False,
        extra_dirs=[],
    )
    assert get_wallpapers(empty) == {}


@WINDOWS_ONLY
def test_missing_directories_are_ignored(tmp_path):
    options = WallpaperOptions(
        desktop_wallpaper=str(tmp_path / "missing.jpg"),
        system_dir=str(tmp_path / "no-system"),
        spotlight_dir=str(tmp_path / "no-spotlight"),
        workshop_dirs=[str(tmp_path / "no-workshop")],
        extra_dirs=[str(tmp_path / "no-extra")],
    )
    assert get_wallpapers(options) == {}


def test_reverse_wallpapers():
    wallpapers = expected_map()
    reversed_map = reverse_wallpapers(wallpapers)
    assert list(reversed_map) == sorted(wallpapers.values())
    for name, path in wallpapers.items():
        assert reversed_map[path] == name

    duplicates = {"b": "p1", "a": "p1", "c": "p2"}
    assert reverse_wallpapers(duplicates) == {"p1": "a", "p2": "c"}


def test_filter_wallpapers():
    wallpapers = expected_map()
    options = fixture_options()

    assert list(filter_wallpapers(wallpapers, keyword="img0", options=options)) == [
        "img0",
        "img0 (2000000001)",
        "img0 (Windows)",
    ]
    assert list(filter_wallpapers(wallpapers, keyword="IMG0", options=options)) == [
        "img0",
        "img0 (2000000001)",
        "img0 (Windows)",
    ]
    assert list(filter_wallpapers(wallpapers, source="desktop", options=options)) == ["current"]
    assert list(filter_wallpapers(wallpapers, source="system", options=options)) == [
        "forest",
        "forest (Nature)",
        "img0",
        "img0 (Windows)",
    ]
    assert list(filter_wallpapers(wallpapers, source="spotlight", options=options)) == [
        "0f9e8d7c6b5a4938271605f4e3d2c1b0",
        "a1b2c3d4e5f60718293a4b5c6d7e8f90",
        "ffffffffffffffffffffffffffffffff",
    ]
    assert list(filter_wallpapers(wallpapers, source="workshop", options=options)) == [
        "img0 (2000000001)",
        "index",
        "四季夏目",
        "四季夏目 (2000000004)",
    ]
    assert list(filter_wallpapers(wallpapers, source="extra", options=options)) == [
        "city",
        "mountain",
    ]
    assert list(filter_wallpapers(wallpapers, extensions="mp4")) == [
        "四季夏目",
        "四季夏目 (2000000004)",
    ]
    assert list(filter_wallpapers(wallpapers, extensions=[".JPG"])) == [
        "current",
        "forest",
        "img0",
        "img0 (2000000001)",
        "img0 (Windows)",
        "index",
        "mountain",
    ]
    assert list(
        filter_wallpapers(
            wallpapers, keyword="夏目", source="workshop", extensions=["mp4"], options=options
        )
    ) == ["四季夏目", "四季夏目 (2000000004)"]
    assert filter_wallpapers(wallpapers) == wallpapers
    assert filter_wallpapers(wallpapers, keyword="不存在的关键词") == {}

    with pytest.raises(WallpaperError):
        filter_wallpapers(wallpapers, source="nowhere", options=options)


def test_export_wallpapers_copy_and_skip(tmp_path):
    wallpapers = expected_map()
    target = tmp_path / "out"
    picked = {"current": wallpapers["current"], "img0": wallpapers["img0"]}

    exported = export_wallpapers(picked, str(target), mode="copy")
    assert list(exported) == ["current", "img0"]
    assert Path(exported["current"]).read_bytes() == Path(picked["current"]).read_bytes()

    # 已存在的目标文件被跳过，不覆盖
    Path(exported["current"]).write_bytes(b"old")
    again = export_wallpapers(picked, str(target), mode="copy")
    assert "current" not in again
    assert "img0" not in again  # img0 也已存在
    assert Path(exported["current"]).read_bytes() == b"old"


def test_export_wallpapers_renames_collisions(tmp_path):
    source_a = str(FIXTURES / "root" / "system" / "Themes" / "img0.jpg")
    source_b = str(FIXTURES / "root" / "system" / "Windows" / "img0.jpg")
    exported = export_wallpapers({"a": source_a, "b": source_b}, str(tmp_path))
    assert Path(exported["a"]).name == "img0.jpg"
    assert Path(exported["b"]).name == "img0_2.jpg"
    assert Path(exported["b"]).is_file()


def test_export_wallpapers_hardlink(tmp_path):
    # 同盘创建硬链接：应指向同一个文件
    source = tmp_path / "src" / "current.jpg"
    source.parent.mkdir()
    source.write_bytes(Path(expected_map()["current"]).read_bytes())
    exported = export_wallpapers({"current": str(source)}, str(tmp_path / "out"), mode="hardlink")
    assert os.path.samefile(source, exported["current"])


def test_export_wallpapers_hardlink_falls_back_on_other_volume(tmp_path):
    # 跨盘时回退为拷贝：内容一致即可（同盘运行时同样是硬链接）
    source = expected_map()["current"]
    exported = export_wallpapers({"current": source}, str(tmp_path / "out"), mode="hardlink")
    assert Path(exported["current"]).read_bytes() == Path(source).read_bytes()


def test_export_wallpapers_errors(tmp_path):
    wallpapers = expected_map()
    with pytest.raises(WallpaperError):
        export_wallpapers(wallpapers, str(tmp_path), mode="teleport")
    with pytest.raises(WallpaperError):
        export_wallpapers({"ghost": str(tmp_path / "ghost.jpg")}, str(tmp_path))


def test_invalid_arguments_raise_wallpaper_error(tmp_path):
    wallpapers = expected_map()
    with pytest.raises(WallpaperError):
        reverse_wallpapers(None)  # type: ignore[arg-type]
    with pytest.raises(WallpaperError):
        filter_wallpapers(None)  # type: ignore[arg-type]
    with pytest.raises(WallpaperError):
        filter_wallpapers(wallpapers, keyword=123)  # type: ignore[arg-type]
    with pytest.raises(WallpaperError):
        filter_wallpapers(wallpapers, extensions=123)  # type: ignore[arg-type]
    # 空 target_dir 不能被解析成当前工作目录
    with pytest.raises(WallpaperError):
        export_wallpapers(wallpapers, "")
    with pytest.raises(WallpaperError):
        export_wallpapers(None, str(tmp_path))  # type: ignore[arg-type]
    with pytest.raises(WallpaperError):
        WallpaperOptions(extra_dirs=None)  # type: ignore[arg-type]


def test_easter_egg(capsys):
    returned = local_wallpaper_Developer()
    captured = capsys.readouterr()
    assert returned == "作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib"
    assert captured.out == "作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib\n"
