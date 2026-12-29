// codechi:test zit
#![cfg(unix)]

use cjin_runner_swift::{on_disk, Package};
use std::{fs, os::unix::fs::symlink, path::Path};

fn resources(top: &Path, path: &str) -> Vec<String> {
    let description = serde_json::json!({
        "targets": [{"name": "Core", "resources": [{"path": path}]}]
    });
    let package = Package::from_describe(top, "", &description.to_string()).unwrap();
    let tracked = ["Package.swift".to_string(), "tracked".to_string()].into();
    package.sources("Core", &tracked, |file| on_disk(top, file)).unwrap().1
}

#[test]
fn untracked_resources_keep_the_links_own_name_and_skip_build_output() {
    let top = std::env::temp_dir().join(format!("jin-swift-resources-{}", std::process::id()));
    fs::create_dir(&top).unwrap();
    fs::create_dir_all(top.join("assets/.build")).unwrap();
    fs::write(top.join("tracked"), "data").unwrap();
    fs::write(top.join("assets/file"), "data").unwrap();
    fs::write(top.join("assets/.build/output"), "data").unwrap();
    symlink("../tracked", top.join("assets/link")).unwrap();
    let untracked = resources(&top, "assets");
    let direct = resources(&top, "assets/link");
    fs::remove_dir_all(top).unwrap();
    assert_eq!(untracked, ["assets/file", "assets/link"]);
    assert_eq!(direct, ["assets/link"]);
}

#[test]
fn a_linked_resource_folder_keeps_its_own_prefix() {
    let top = std::env::temp_dir().join(format!("jin-swift-folder-{}", std::process::id()));
    fs::create_dir(&top).unwrap();
    fs::create_dir_all(top.join("assets/sub")).unwrap();
    fs::write(top.join("assets/sub/file"), "data").unwrap();
    symlink("assets", top.join("linked")).unwrap();
    let untracked = resources(&top, "linked");
    fs::remove_dir_all(top).unwrap();
    assert_eq!(untracked, ["linked/sub/file"]);
}

#[test]
fn an_outside_link_is_excluded_directly_and_under_a_resource_folder() {
    let home = std::env::temp_dir().join(format!("jin-swift-outside-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    let top = home.join("repo");
    fs::create_dir_all(top.join("assets")).unwrap();
    fs::write(home.join("outside"), "data").unwrap();
    symlink("../../outside", top.join("assets/link")).unwrap();
    let untracked = resources(&top, "assets");
    let direct = resources(&top, "assets/link");
    fs::remove_dir_all(home).unwrap();
    assert!(direct.is_empty(), "{direct:?}");
    assert!(untracked.is_empty(), "{untracked:?}");
}
