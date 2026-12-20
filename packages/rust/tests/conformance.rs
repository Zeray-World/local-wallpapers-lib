//! 共享夹具一致性测试：扫描、反向、筛选、导出与彩蛋。
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use local_wallpapers::{
    export_wallpapers, filter_wallpapers, get_wallpapers_with, local_wallpaper_Developer,
    reverse_wallpapers, Error, ExportMode, Filter, WallpaperOptions, DEVELOPER_TEXT,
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
    let root = fixtures_dir().join("root");
    WallpaperOptions {
        desktop_wallpaper: Some(root.join("desktop").join("current.jpg")),
        system_dir: Some(root.join("system")),
        spotlight_dir: Some(root.join("spotlight").join("Assets")),
        workshop_dirs: vec![root.join("workshop").join("431960")],
        extra_dirs: vec![root.join("extra")],
        ..Default::default()
    }
}

/// 解析 expected.json（顶层是扁平的 {字符串: 字符串} 对象）。
fn parse_flat_object(text: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0usize;
    let skip_ws = |index: &mut usize| {
        while *index < chars.len() && chars[*index].is_whitespace() {
            *index += 1;
        }
    };
    let parse_string = |index: &mut usize| -> String {
        *index += 1; // 开头的引号
        let mut out = String::new();
        while *index < chars.len() {
            let c = chars[*index];
            *index += 1;
            if c == '"' {
                break;
            }
            if c == '\\' && *index < chars.len() {
                let next = chars[*index];
                *index += 1;
                match next {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    other => out.push(other),
                }
            } else {
                out.push(c);
            }
        }
        out
    };

    let mut entries = Vec::new();
    while index < chars.len() {
        skip_ws(&mut index);
        if index >= chars.len() || chars[index] != '"' {
            index += 1;
            continue;
        }
        let key = parse_string(&mut index);
        skip_ws(&mut index);
        if index < chars.len() && chars[index] == ':' {
            index += 1;
        }
        skip_ws(&mut index);
        if index < chars.len() && chars[index] == '"' {
            let value = parse_string(&mut index);
            entries.push((key, value));
        }
    }
    entries
}

fn expected_map() -> BTreeMap<String, String> {
    let fixtures = fixtures_dir();
    let text = fs::read_to_string(fixtures.join("expected.json")).expect("read expected.json");
    parse_flat_object(&text)
        .into_iter()
        .map(|(name, rel)| {
            let mut path = fixtures.clone();
            for part in rel.split('/') {
                path.push(part);
            }
            (name, path.to_string_lossy().into_owned())
        })
        .collect()
}

fn temp_dir(tag: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "local-wallpapers-rs-{tag}-{}-{stamp}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[cfg(windows)]
#[test]
fn fixture_scan_matches_expected() {
    let result = get_wallpapers_with(&fixture_options()).expect("scan");
    let expected = expected_map();
    assert_eq!(result, expected);
    let keys: Vec<&String> = result.keys().collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
}

#[cfg(windows)]
#[test]
fn same_path_is_collected_once() {
    let desktop = fixtures_dir()
        .join("root")
        .join("system")
        .join("Windows")
        .join("img0.jpg");
    let options = WallpaperOptions {
        desktop_wallpaper: Some(desktop.clone()),
        ..fixture_options()
    };
    let result = get_wallpapers_with(&options).expect("scan");
    assert_eq!(
        result.get("img0"),
        Some(&desktop.to_string_lossy().into_owned())
    );
    assert_eq!(
        result.get("img0 (Themes)"),
        Some(
            &fixtures_dir()
                .join("root")
                .join("system")
                .join("Themes")
                .join("img0.jpg")
                .to_string_lossy()
                .into_owned()
        )
    );
    assert!(!result.contains_key("img0 (Windows)"));
    assert_eq!(result.len(), expected_map().len() - 1);
}

#[cfg(windows)]
#[test]
fn sources_can_be_disabled() {
    let only_extra = WallpaperOptions {
        include_desktop: false,
        include_system: false,
        include_spotlight: false,
        include_workshop: false,
        ..fixture_options()
    };
    let result = get_wallpapers_with(&only_extra).expect("scan");
    let keys: Vec<&str> = result.keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["city", "mountain"]);

    let empty = WallpaperOptions {
        include_desktop: false,
        include_system: false,
        include_spotlight: false,
        include_workshop: false,
        extra_dirs: Vec::new(),
        ..fixture_options()
    };
    assert!(get_wallpapers_with(&empty).expect("scan").is_empty());
}

#[cfg(windows)]
#[test]
fn missing_directories_are_ignored() {
    let missing = temp_dir("missing");
    let options = WallpaperOptions {
        desktop_wallpaper: Some(missing.join("a.jpg")),
        system_dir: Some(missing.join("system")),
        spotlight_dir: Some(missing.join("spotlight")),
        workshop_dirs: vec![missing.join("workshop")],
        extra_dirs: vec![missing.join("extra")],
        ..Default::default()
    };
    assert!(get_wallpapers_with(&options).expect("scan").is_empty());
    let _ = fs::remove_dir_all(&missing);
}

#[test]
fn reverse_wallpapers_keeps_first_name_per_path() {
    let wallpapers = expected_map();
    let reversed = reverse_wallpapers(&wallpapers);
    let mut paths: Vec<&String> = wallpapers.values().collect();
    paths.sort();
    let reversed_keys: Vec<&String> = reversed.keys().collect();
    assert_eq!(reversed_keys, paths);
    for (name, path) in &wallpapers {
        assert_eq!(reversed.get(path), Some(name));
    }

    let mut duplicates = BTreeMap::new();
    duplicates.insert("b".to_string(), "p1".to_string());
    duplicates.insert("a".to_string(), "p1".to_string());
    duplicates.insert("c".to_string(), "p2".to_string());
    let result = reverse_wallpapers(&duplicates);
    assert_eq!(result.get("p1").map(String::as_str), Some("a"));
    assert_eq!(result.get("p2").map(String::as_str), Some("c"));
}

#[test]
fn filter_wallpapers_conditions() {
    let wallpapers = expected_map();
    let options = fixture_options();
    let keys = |filter: &Filter| -> Vec<String> {
        filter_wallpapers(&wallpapers, filter)
            .expect("filter")
            .into_keys()
            .collect()
    };

    assert_eq!(
        keys(&Filter::new().keyword("img0").options(&options)),
        vec!["img0", "img0 (2000000001)", "img0 (Windows)"]
    );
    assert_eq!(
        keys(&Filter::new().keyword("IMG0").options(&options)),
        vec!["img0", "img0 (2000000001)", "img0 (Windows)"]
    );
    assert_eq!(
        keys(&Filter::new().source("desktop").options(&options)),
        vec!["current"]
    );
    assert_eq!(
        keys(&Filter::new().source("system").options(&options)),
        vec!["forest", "forest (Nature)", "img0", "img0 (Windows)"]
    );
    assert_eq!(
        keys(&Filter::new().source("spotlight").options(&options)),
        vec![
            "0f9e8d7c6b5a4938271605f4e3d2c1b0",
            "a1b2c3d4e5f60718293a4b5c6d7e8f90",
            "ffffffffffffffffffffffffffffffff"
        ]
    );
    assert_eq!(
        keys(&Filter::new().source("workshop").options(&options)),
        vec![
            "img0 (2000000001)",
            "index",
            "四季夏目",
            "四季夏目 (2000000004)"
        ]
    );
    assert_eq!(
        keys(&Filter::new().source("extra").options(&options)),
        vec!["city", "mountain"]
    );
    assert_eq!(
        keys(&Filter::new().extensions(["mp4"])),
        vec!["四季夏目", "四季夏目 (2000000004)"]
    );
    assert_eq!(
        keys(&Filter::new().extensions([".JPG"])),
        vec![
            "current",
            "forest",
            "img0",
            "img0 (2000000001)",
            "img0 (Windows)",
            "index",
            "mountain"
        ]
    );
    assert_eq!(
        keys(
            &Filter::new()
                .keyword("夏目")
                .source("workshop")
                .extensions(["mp4"])
                .options(&options)
        ),
        vec!["四季夏目", "四季夏目 (2000000004)"]
    );
    assert_eq!(
        keys(&Filter::new()),
        wallpapers.keys().cloned().collect::<Vec<_>>()
    );
    assert!(keys(&Filter::new().keyword("不存在的关键词")).is_empty());
    assert!(filter_wallpapers(
        &wallpapers,
        &Filter::new().source("nowhere").options(&options)
    )
    .is_err());
}

#[test]
fn export_copies_and_skips_existing() {
    let wallpapers = expected_map();
    let target = temp_dir("export-copy").join("out");
    let mut picked = BTreeMap::new();
    picked.insert("current".to_string(), wallpapers["current"].clone());
    picked.insert("img0".to_string(), wallpapers["img0"].clone());

    let exported = export_wallpapers(&picked, &target, ExportMode::Copy).expect("export");
    assert_eq!(
        exported.keys().cloned().collect::<Vec<_>>(),
        vec!["current", "img0"]
    );
    assert_eq!(
        fs::read(&exported["current"]).expect("read"),
        fs::read(&picked["current"]).expect("read")
    );

    fs::write(&exported["current"], b"old").expect("write");
    let again = export_wallpapers(&picked, &target, ExportMode::Copy).expect("export");
    assert!(again.is_empty());
    assert_eq!(fs::read(&exported["current"]).expect("read"), b"old");
    let _ = fs::remove_dir_all(target.parent().expect("parent"));
}

#[test]
fn export_renames_collisions() {
    let root = fixtures_dir().join("root").join("system");
    let mut picked = BTreeMap::new();
    picked.insert(
        "a".to_string(),
        root.join("Themes")
            .join("img0.jpg")
            .to_string_lossy()
            .into_owned(),
    );
    picked.insert(
        "b".to_string(),
        root.join("Windows")
            .join("img0.jpg")
            .to_string_lossy()
            .into_owned(),
    );
    let target = temp_dir("export-collision");
    let exported = export_wallpapers(&picked, &target, ExportMode::Copy).expect("export");
    assert!(exported["a"].ends_with("img0.jpg"));
    assert!(exported["b"].ends_with("img0_2.jpg"));
    assert!(Path::new(&exported["b"]).is_file());
    let _ = fs::remove_dir_all(&target);
}

#[test]
fn export_hardlink_and_fallback() {
    let work = temp_dir("export-hardlink");
    let source = work.join("src").join("current.jpg");
    fs::create_dir_all(source.parent().expect("parent")).expect("mkdir");
    fs::copy(&expected_map()["current"], &source).expect("copy");
    let mut picked = BTreeMap::new();
    picked.insert("current".to_string(), source.to_string_lossy().into_owned());
    let exported =
        export_wallpapers(&picked, work.join("out"), ExportMode::Hardlink).expect("export");
    assert_eq!(
        fs::metadata(&source).expect("meta").len(),
        fs::metadata(&exported["current"]).expect("meta").len()
    );

    // 跨盘时回退为拷贝：内容一致即可
    let mut fixture_picked = BTreeMap::new();
    fixture_picked.insert("current".to_string(), expected_map()["current"].clone());
    let fallback = export_wallpapers(&fixture_picked, work.join("out2"), ExportMode::Hardlink)
        .expect("export");
    assert_eq!(
        fs::read(&fallback["current"]).expect("read"),
        fs::read(&expected_map()["current"]).expect("read")
    );
    let _ = fs::remove_dir_all(&work);
}

#[test]
fn export_errors() {
    let target = temp_dir("export-errors");
    let mut ghost = BTreeMap::new();
    ghost.insert(
        "ghost".to_string(),
        target.join("ghost.jpg").to_string_lossy().into_owned(),
    );
    assert!(export_wallpapers(&ghost, &target, ExportMode::Copy).is_err());
    let _ = fs::remove_dir_all(&target);
}

#[test]
fn export_rejects_empty_target_dir() {
    let wallpapers = expected_map();
    let result = export_wallpapers(&wallpapers, "", ExportMode::Copy);
    assert!(matches!(result, Err(Error::InvalidArgument(_))));
}

#[test]
fn easter_egg_returns_developer_text() {
    let returned = local_wallpaper_Developer();
    assert_eq!(returned, DEVELOPER_TEXT);
    assert_eq!(
        returned,
        "作者:Zeray\ngithub项目地址:https://github.com/Zeray-World/local-wallpapers-lib"
    );
}
