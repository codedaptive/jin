// codechi:test zit
use cjin_runner::{find_root_manifest, RootManifest::*};
use std::{fs, path::Path};

fn repository(top: &Path, files: &[&str], skipped: &[&str], removed: &[&str]) {
    for path in files {
        fs::create_dir_all(top.join(path).parent().unwrap()).unwrap();
        fs::write(top.join(path), "").unwrap();
    }
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git").current_dir(top)
            .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", top.join("gitconfig"))
            .args(["-c", "user.name=Jin", "-c", "user.email=jin@example.invalid"])
            .args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
    };
    git(&["init"]);
    git(&["add", "."]);
    git(&["commit", "-m", "packages"]);
    git(&[&["update-index", "--skip-worktree"], skipped].concat());
    for path in removed {
        fs::remove_file(top.join(path)).unwrap();
    }
}

fn no_package(root: &str) -> cjin_runner::RootManifest {
    Missing(format!(
        "4:The root {root} holds no Cargo.toml.\ntool fault: no-package; slower path: the Cargo.toml added at {root}, or {root} taken out of the runner's roots in jin.toml"
    ))
}

#[test]
fn manifest_at_the_declared_root() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path();
    fs::create_dir(top.join("d")).unwrap();
    repository(
        top,
        &["Cargo.toml", "a/Cargo.toml", "b/Cargo.toml", "c/Cargo.toml", "e/src/lib.rs", "f/src/lib.rs", "g[1]/Cargo.toml"],
        &["b/Cargo.toml", "Cargo.toml", "e/src/lib.rs", "g[1]/Cargo.toml"],
        &["b/Cargo.toml", "c/Cargo.toml", "Cargo.toml", "e/src/lib.rs", "f/src/lib.rs", "g[1]/Cargo.toml"],
    );
    for (root, expected) in [
        ("a", Present),
        ("b", LeftOut("b/Cargo.toml".into())),
        (".", LeftOut("Cargo.toml".into())),
        ("", LeftOut("Cargo.toml".into())),
        ("e", LeftOut("e/Cargo.toml".into())),
        ("g[1]", LeftOut("g[1]/Cargo.toml".into())),
        ("c", no_package("c")),
        ("d", no_package("d")),
        ("f", no_package("f")),
    ] {
        assert_eq!(find_root_manifest(top, root, "Cargo.toml"), expected, "{root:?}");
    }
}

#[test]
fn a_git_fault_is_a_missing_manifest_tool_fault() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path();
    fs::write(top.join(".git"), "garbage").unwrap();
    fs::create_dir(top.join("a")).unwrap();
    match find_root_manifest(top, "a", "Cargo.toml") {
        Missing(text) => {
            assert!(text.starts_with("4:"), "{text}");
            assert_eq!(text.lines().last(), Some("tool fault: git; slower path: the same command once git answers"));
        }
        other => panic!("expected Missing, got {other:?}"),
    }
}

#[test]
fn a_top_with_no_manifest_tracked_is_left_out_only_when_every_tracked_file_is() {
    for (kept, expected) in [(None, LeftOut("Cargo.toml".into())), (Some("y/lib.rs"), no_package("."))] {
        let tmp = tempfile::tempdir().unwrap();
        let top = tmp.path();
        let files: Vec<&str> = ["x/lib.rs"].into_iter().chain(kept).collect();
        repository(top, &files, &["x/lib.rs"], &["x/lib.rs"]);
        for root in [".", ""] {
            assert_eq!(find_root_manifest(top, root, "Cargo.toml"), expected, "{root:?} {kept:?}");
        }
    }
}
