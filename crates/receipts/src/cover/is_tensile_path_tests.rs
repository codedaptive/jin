use super::is_tensile_path;

#[test]
fn tensile_folders_and_everything_under_them_are_tensile() {
    for path in [
        "validation/tensile",
        "validation/tensile/unit/0123456789abcdef.json",
        "validation/tensile/unit/tests-0011.txt",
        ".tensile",
        ".tensile/index.json",
        ".tensile/logs/a.log",
    ] {
        assert!(is_tensile_path(path), "{path}");
    }
}

#[test]
fn neighbours_of_the_tensile_folders_are_not_tensile() {
    for path in [
        "validation",
        "validation/other/x.json",
        "validation/tensile-old/x.json",
        "validation/tensiles",
        ".tensilerc",
        "src/.tensile/x",
        "src/validation/tensile/x.json",
    ] {
        assert!(!is_tensile_path(path), "{path}");
    }
}
