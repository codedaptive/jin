use std::fs;
use std::panic;

use super::{plain_path, World};

#[test]
#[ignore = "acceptance: make accept"]
fn new_makes_the_folders_and_the_shim_and_drop_removes_them() {
    let w = World::new();
    let root = w.root.clone();
    assert!(w.home.is_dir(), "home {}", w.home.display());
    assert!(w.cargo_home.is_dir(), "cargo home {}", w.cargo_home.display());
    assert_eq!(fs::read_dir(&w.cargo_home).unwrap().count(), 0, "cargo home starts empty");
    assert!(w.cargo_home.starts_with(&w.root));
    let shim = if cfg!(windows) { "cargo.cmd" } else { "cargo" };
    assert!(w.bin.join(shim).is_file(), "shim {shim} in {}", w.bin.display());
    assert_eq!(fs::read_to_string(&w.marks).unwrap(), "");
    assert!(!w.pids.exists());
    assert!(w.root.starts_with(plain_path(fs::canonicalize(std::env::temp_dir()).unwrap())));
    assert!(!w.root.to_string_lossy().starts_with(r"\\?\"), "root {} is verbatim", w.root.display());
    drop(w);
    assert!(!root.exists(), "{} left behind", root.display());
}

#[test]
#[ignore = "acceptance: make accept"]
fn two_worlds_get_two_folders() {
    let a = World::new();
    let b = World::new();
    assert_ne!(a.root, b.root);
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_setup_that_fails_after_the_root_is_made_removes_the_root() {
    let root = std::env::temp_dir().join(format!("ccjin-accept-failing-setup-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    // A file where the world's bin folder goes: making bin fails after home is made.
    fs::write(root.join("bin"), "not a folder").unwrap();
    let setup = panic::catch_unwind(|| World::in_root(root.clone()));
    assert!(setup.is_err(), "making bin over a file must fail");
    assert!(!root.exists(), "{} left behind", root.display());
}
