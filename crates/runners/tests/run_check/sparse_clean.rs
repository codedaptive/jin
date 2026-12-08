//! Spec s7: a sparse folder is clean without edits inside its patterns or staged edits, even if a left-out file is
//! edited on disk. An inside deletion is an edit even with only skip-worktree set. A jj path outside the patterns that
//! `@` deletes is an edit with its file on disk. The jj rows skip without jj.
//! Receipt folders are never an edit.

use super::support::TempDir;
use std::fs;
use std::path::Path;
use std::process::Command;

const JJ_CONFIG: [&str; 6] = [
    "--config",
    "user.name=t",
    "--config",
    "user.email=t@example.invalid",
    "--config",
    "snapshot.auto-track=all()",
];

fn jj(dir: &Path, args: &[&str]) {
    let output = Command::new("jj").args(JJ_CONFIG).args(args).current_dir(dir).output().unwrap();
    assert!(output.status.success(), "jj {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

fn jj_runs() -> bool {
    Command::new("jj").arg("--version").output().is_ok_and(|output| output.status.success())
}

fn git(dir: &TempDir, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir.path(""))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", dir.outside("no-global-config"))
        .env("HOME", dir.outside("scratch"))
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?} failed: {}", String::from_utf8_lossy(&output.stderr));
}

fn committed(is_jj: bool, name: &str) -> TempDir {
    let dir = TempDir::new();
    if is_jj {
        jj(&dir.path(""), &["git", "init", "--colocate"]);
    }
    fs::create_dir(dir.path("keep")).unwrap();
    fs::write(dir.path("keep/k.txt"), "original\n").unwrap();
    fs::create_dir(dir.path("outside")).unwrap();
    fs::write(dir.path("outside/o.txt"), "outside\n").unwrap();
    fs::write(dir.path("outside/other.txt"), "other\n").unwrap();
    if is_jj {
        jj(&dir.path(""), &["commit", "-m", "initial"]);
        if name == "jj deleted in at left out on disk" {
            fs::remove_file(dir.path("outside/o.txt")).unwrap();
        }
        jj(&dir.path(""), &["sparse", "set", "--clear", "--add", "keep"]);
    } else {
        git(&dir, &["add", "."]);
        git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
        if name == "git staged left out" {
            fs::write(dir.path("outside/o.txt"), "staged\n").unwrap();
            git(&dir, &["add", "outside/o.txt"]);
        }
        if name != "git bit-only deleted" {
            git(&dir, &["sparse-checkout", "set", "--cone", "keep"]);
        }
    }
    dir
}

#[test]
fn a_sparse_folder_is_clean_until_an_edit_inside_its_patterns() {
    let mut failures = Vec::new();
    let has_jj = jj_runs();
    for (name, is_jj, edit, expected) in [
        ("jj clean", true, false, true),
        ("jj edited", true, true, false),
        ("jj left out edited on disk", true, false, true),
        ("jj deleted in at left out on disk", true, false, false),
        ("git clean", false, false, true),
        ("git edited", false, true, false),
        ("git staged left out", false, false, false),
        ("git left out edited on disk", false, false, true),
        ("git bit-only deleted", false, false, false),
    ] {
        if is_jj && !has_jj {
            println!("skip: jj is not on PATH");
            continue;
        }
        let dir = committed(is_jj, name);
        if name != "git bit-only deleted" && dir.path("outside/other.txt").exists() {
            failures.push(format!("{name}: sparse checkout did not leave out outside/other.txt"));
            continue;
        }
        if name != "git bit-only deleted" && name != "git staged left out"
            && (dir.path("outside/o.txt").exists() || !dir.path("keep/k.txt").is_file())
        {
            failures.push(format!("{name}: sparse checkout did not leave out outside/o.txt and keep keep/k.txt"));
            continue;
        }
        if edit {
            fs::write(dir.path("keep/k.txt"), "edited\n").unwrap();
        }
        if name.ends_with("left out edited on disk") {
            // The setup runs no jj after the edit, and the reads pass --ignore-working-copy, so `@` never holds it.
            fs::create_dir_all(dir.path("outside")).unwrap();
            fs::write(dir.path("outside/o.txt"), "edited\n").unwrap();
        }
        if name == "jj deleted in at left out on disk" {
            fs::create_dir_all(dir.path("outside")).unwrap();
            fs::write(dir.path("outside/o.txt"), "outside\n").unwrap();
            git(&dir, &["ls-files", "--error-unmatch", "outside/o.txt"]);
            let status = Command::new("git").args(["status", "--porcelain", "--", "outside/o.txt"])
                .current_dir(dir.path("")).output().unwrap();
            assert!(status.status.success() && status.stdout.is_empty(), "{name}: git must see no change to the path");
        }
        if name == "git bit-only deleted" {
            git(&dir, &["update-index", "--skip-worktree", "keep/k.txt"]);
            fs::remove_file(dir.path("keep/k.txt")).unwrap();
        }
        let got = runners::folder_clean(&dir.path(""));
        if got != Ok(expected) {
            failures.push(format!("{name}: expected Ok({expected}), got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn receipt_folders_are_not_edits_in_a_plain_repository() {
    let mut failures = Vec::new();
    for (name, expected) in [
        ("control: unchanged", true),
        ("1: untracked validation receipt", true),
        ("1b: untracked .jin receipt", true),
        ("2a: unstaged receipt deletion", true),
        ("2b: staged receipt deletion", true),
        ("2c: bit-only receipt deletion", true),
        ("3: edited jin.toml", false),
        ("4: untracked source file", false),
    ] {
        let dir = TempDir::new();
        for path in ["src/a.txt", "jin.toml", "validation/jin/r1.json", ".jin/r2.json"] {
            fs::create_dir_all(dir.path(path).parent().unwrap()).unwrap();
            fs::write(dir.path(path), "original\n").unwrap();
        }
        git(&dir, &["add", "."]);
        git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
        match name {
            "1: untracked validation receipt" => fs::write(dir.path("validation/jin/new.json"), "receipt\n").unwrap(),
            "1b: untracked .jin receipt" => fs::write(dir.path(".jin/new.json"), "receipt\n").unwrap(),
            "2a: unstaged receipt deletion" => fs::remove_file(dir.path("validation/jin/r1.json")).unwrap(),
            "2b: staged receipt deletion" => git(&dir, &["rm", "validation/jin/r1.json"]),
            "2c: bit-only receipt deletion" => {
                git(&dir, &["update-index", "--skip-worktree", "validation/jin/r1.json"]);
                fs::remove_file(dir.path("validation/jin/r1.json")).unwrap();
            }
            "3: edited jin.toml" => fs::write(dir.path("jin.toml"), "edited\n").unwrap(),
            "4: untracked source file" => fs::write(dir.path("src/new.txt"), "new\n").unwrap(),
            _ => {}
        }
        let got = runners::folder_clean(&dir.path(""));
        if got != Ok(expected) {
            failures.push(format!("{name}: expected Ok({expected}), got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
