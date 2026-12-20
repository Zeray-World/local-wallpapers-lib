"""创意工坊辅助测试：参数校验与本地目录轮询。"""
from __future__ import annotations

import threading
import time
from pathlib import Path

import pytest

from local_wallpapers import (
    WallpaperError,
    WallpaperOptions,
    WorkshopTimeoutError,
    open_workshop_item,
    wait_for_workshop_item,
    workshop_url,
)

FIXTURES = Path(__file__).resolve().parents[3] / "shared" / "fixtures"


def fixture_options() -> WallpaperOptions:
    return WallpaperOptions(
        workshop_dirs=[str(FIXTURES / "root" / "workshop" / "431960")]
    )


def test_workshop_url_validation():
    assert workshop_url("1970533228") == "steam://url/CommunityFilePage/1970533228"
    for bad in ["", "abc", "123abc", "../123", "12 3", 1970533228]:
        with pytest.raises(WallpaperError):
            workshop_url(bad)
        with pytest.raises(WallpaperError):
            open_workshop_item(bad)  # type: ignore[arg-type]


def test_wait_finds_existing_item():
    item_dir = FIXTURES / "root" / "workshop" / "431960" / "1970533228"
    result = wait_for_workshop_item(
        "1970533228", timeout=0, interval=0.05, options=fixture_options()
    )
    assert Path(result) == item_dir


def test_wait_times_out():
    started = time.monotonic()
    with pytest.raises(WorkshopTimeoutError):
        wait_for_workshop_item("9999999999", timeout=0.2, interval=0.05, options=fixture_options())
    assert time.monotonic() - started < 5


def test_wait_returns_when_item_appears_later(tmp_path):
    workshop = tmp_path / "431960"
    workshop.mkdir()

    def download() -> None:
        time.sleep(0.15)
        item = workshop / "555000111"
        item.mkdir()
        (item / "project.json").write_text('{"title": "later"}', encoding="utf-8")

    thread = threading.Thread(target=download, daemon=True)
    thread.start()
    result = wait_for_workshop_item(
        "555000111",
        timeout=5,
        interval=0.05,
        options=WallpaperOptions(workshop_dirs=[str(workshop)]),
    )
    thread.join(timeout=5)
    assert Path(result) == workshop / "555000111"


def test_wait_rejects_invalid_timeout():
    for bad in (None, float("nan"), "300"):
        with pytest.raises(WallpaperError):
            wait_for_workshop_item("1970533228", timeout=bad, options=fixture_options())  # type: ignore[arg-type]


def test_wait_without_workshop_directory_raises(tmp_path):
    with pytest.raises(WallpaperError):
        wait_for_workshop_item(
            "1970533228",
            timeout=0.1,
            options=WallpaperOptions(workshop_dirs=[str(tmp_path / "missing")]),
        )
