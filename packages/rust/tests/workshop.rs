//! 创意工坊辅助测试：参数校验与本地目录轮询。
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use local_wallpapers::{
    open_workshop_item, wait_for_workshop_item_with, workshop_url, Error, WallpaperOptions,
};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("repo root")
        .join("shared")
        .join("fixtures")
}

fn fixture_options() -> WallpaperOptions {
    WallpaperOptions {
        workshop_dirs: vec![fixtures_dir().join("root").join("workshop").join("431960")],
        ..Default::default()
    }
}

fn temp_dir(tag: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "local-wallpapers-rs-workshop-{tag}-{}-{stamp}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn workshop_url_validation() {
    assert_eq!(
        workshop_url("1970533228").expect("url"),
        "steam://url/CommunityFilePage/1970533228"
    );
    for bad in ["", "abc", "123abc", "../123", "12 3"] {
        assert!(matches!(workshop_url(bad), Err(Error::InvalidArgument(_))));
        assert!(matches!(
            open_workshop_item(bad),
            Err(Error::InvalidArgument(_))
        ));
    }
}

#[test]
fn wait_finds_existing_item() {
    let expected = fixture_options().workshop_dirs[0].join("1970533228");
    let result = wait_for_workshop_item_with(
        "1970533228",
        Duration::ZERO,
        Duration::from_millis(50),
        &fixture_options(),
    )
    .expect("found");
    assert_eq!(result, expected);
}

#[test]
fn wait_times_out() {
    let started = std::time::Instant::now();
    let result = wait_for_workshop_item_with(
        "9999999999",
        Duration::from_millis(200),
        Duration::from_millis(50),
        &fixture_options(),
    );
    assert!(matches!(result, Err(Error::WorkshopTimeout(_))));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn wait_returns_when_item_appears_later() {
    let workshop = temp_dir("later").join("431960");
    fs::create_dir_all(&workshop).expect("mkdir");
    let workshop_for_thread = workshop.clone();
    let handle = thread::spawn(move || {
        thread::sleep(Duration::from_millis(150));
        let item = workshop_for_thread.join("555000111");
        fs::create_dir_all(&item).expect("mkdir item");
        fs::write(item.join("project.json"), r#"{"title": "later"}"#).expect("write");
    });

    let options = WallpaperOptions {
        workshop_dirs: vec![workshop.clone()],
        ..Default::default()
    };
    let result = wait_for_workshop_item_with(
        "555000111",
        Duration::from_secs(5),
        Duration::from_millis(50),
        &options,
    )
    .expect("found");
    handle.join().expect("thread");
    assert_eq!(result, workshop.join("555000111"));
    let _ = fs::remove_dir_all(workshop.parent().expect("parent"));
}

#[test]
fn wait_without_workshop_directory_raises() {
    let missing = temp_dir("none").join("missing");
    let options = WallpaperOptions {
        workshop_dirs: vec![missing.clone()],
        ..Default::default()
    };
    let result = wait_for_workshop_item_with(
        "1970533228",
        Duration::from_millis(100),
        Duration::from_millis(20),
        &options,
    );
    assert!(matches!(result, Err(Error::Other(_))));
    let _ = fs::remove_dir_all(missing.parent().expect("parent"));
}
