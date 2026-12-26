use super::place_copy;
use crate::origin::Origin;
use std::fs;

#[test]
fn place_copy_renames_a_whole_copy_under_its_sibling_lock() {
    for (row, taken) in [("placed", false), ("destination taken", true)] {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("work");
        let dir = root.path().join("cache");
        fs::create_dir_all(target.join("debug")).unwrap();
        fs::write(target.join("debug/libone.rlib"), "built").unwrap();
        fs::create_dir(&dir).unwrap();
        let dest = dir.join("a".repeat(40));
        if taken {
            fs::create_dir(&dest).unwrap();
            fs::write(dest.join("first"), "won").unwrap();
        }
        let origin = Origin { commit: "a".repeat(40), top: root.path().into(), target: target.clone() };
        assert_eq!(place_copy(&dir, &origin, &dest), !taken, "{row}");
        let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        assert_eq!(names, ["a".repeat(40)], "{row}");
        if taken {
            assert_eq!(fs::read_to_string(dest.join("first")).unwrap(), "won", "{row}");
            assert!(!dest.join("debug").exists(), "{row}");
        } else {
            assert_eq!(fs::read_to_string(dest.join("debug/libone.rlib")).unwrap(), "built", "{row}");
            assert!(dest.join(".cjin-origin").is_file(), "{row}");
            assert!(!dest.join(".cjin-lock").exists(), "{row}");
        }
    }
}
