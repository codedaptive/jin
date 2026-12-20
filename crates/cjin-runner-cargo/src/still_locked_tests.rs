use super::still_locked;
use std::{fs, time::{SystemTime, UNIX_EPOCH}};

fn check(case: &str, expected: bool) {
    let root = std::env::temp_dir().join(format!("jin-still-locked-{}-{}-{case}",
        std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    let folder = root.join("folder");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(".cjin-lock");
    let file = fs::File::create(&path).unwrap();
    match case {
        "untouched" => (),
        "removed" => fs::remove_file(&path).unwrap(),
        "replaced" => {
            fs::remove_file(&path).unwrap();
            fs::write(&path, []).unwrap();
        }
        "folder_renamed" => fs::rename(&folder, root.join("moved")).unwrap(),
        _ => unreachable!(),
    }
    assert_eq!(still_locked(&path, &file), expected, "{case}");
    drop(file);
    fs::remove_dir_all(root).unwrap();
}

macro_rules! cases {
    ($(($name:ident, $case:literal, $expected:literal)),* $(,)?) => {
        $(#[test] fn $name() { check($case, $expected); })*
    };
}

cases!(
    (untouched, "untouched", true),
    (removed, "removed", false),
    (replaced, "replaced", false),
    (folder_renamed, "folder_renamed", false),
);
