use super::rebuild_bin_exe_users;
use std::{env::consts::EXE_EXTENSION, fs};

#[test]
fn rebuild_bin_exe_users_removes_only_harnesses_with_outside_programs() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    let deps = target.join("debug/deps");
    fs::create_dir_all(&deps).unwrap();
    let local = format!("# env-dep:CARGO_BIN_EXE_x={}\n",
        target.join("debug/x").display().to_string().replace('\\', "\\\\"));
    let outside = "# env-dep:CARGO_BIN_EXE_y=/elsewhere/debug/y\n";
    for (stem, lines, present, kept) in [
        ("outside", format!("{local}{outside}"), true, false),
        ("local", local, true, true),
        ("other", "# env-dep:OTHER=/elsewhere\n".to_owned(), true, true),
        ("missing", outside.to_owned(), false, false),
    ] {
        let executable = deps.join(stem).with_extension(EXE_EXTENSION);
        fs::write(deps.join(format!("{stem}.d")), format!("{stem}: src.rs\n{lines}")).unwrap();
        if present {
            fs::write(&executable, "harness").unwrap();
        }
        rebuild_bin_exe_users(&target).unwrap();
        assert_eq!(executable.try_exists().unwrap(), kept, "{stem}");
    }
}
