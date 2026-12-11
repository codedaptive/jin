use std::fs;
use std::path::Path;

use super::scratch_repo::{Scratch, CHECK};

fn run(folder: &Path, args: &[&str]) -> (u8, String) {
    let args = args.iter().map(|arg| (*arg).to_string()).collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &crate::seam::Wired,
        folder,
        None,
        None,
        None,
        None,
        0,
        &moot,
        &mut out,
        &mut err,
    );
    (code, String::from_utf8(out).unwrap())
}

fn has_jin(folder: &Path) -> bool {
    fs::read_dir(folder).unwrap().any(|entry| {
        let entry = entry.unwrap();
        entry.file_name() == ".jin" || (entry.file_type().unwrap().is_dir() && has_jin(&entry.path()))
    })
}

#[test]
fn nested_jj_rejects_each_repository_verb() {
    let cases: &[(&str, &[&str], bool)] = &[
        ("checks", &["checks"], false),
        ("checks json", &["checks", "--json"], true),
        ("status", &["status"], false),
        ("proven", &["proven", "HEAD"], false),
        ("run declared", &["run", "demo"], false),
        ("run command", &["run", "--", "git", "status"], false),
        ("show", &["show", "demo"], false),
        ("reproduce", &["reproduce", "demo", "--at", "HEAD"], false),
        ("init", &["init", "--no-learn"], false),
        ("learn", &["learn", "demo"], false),
        ("clean", &["clean"], false),
    ];
    let mut failures = Vec::new();
    for (name, args, json) in cases {
        let repo = Scratch::fixture();
        repo.commit("fixture");
        let nested = repo.0.join("nested");
        fs::create_dir_all(nested.join(".jj")).unwrap();
        let (code, out) = run(&nested, args);
        let correct_answer = if *json {
            let value = serde_json::from_str::<serde_json::Value>(&out).ok();
            value.as_ref().is_some_and(|v| v.is_object()
                && v["error"] == "not a git repository"
                && v["exit"] == 2
                && v["next"] == "run in a colocated jj folder or a git checkout")
        } else {
            out == "ccjin: not a git repository\nnext: run in a colocated jj folder or a git checkout\n"
        };
        if code != 2 || !correct_answer || has_jin(&repo.0)
            || nested.join("jin.toml").exists() || fs::read_to_string(repo.0.join("jin.toml")).unwrap() != CHECK
        {
            failures.push(format!("{name}: exit {code}, stdout {out:?}, .jin present: {}", has_jin(&repo.0)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn lone_jj_reports_the_colocated_next_step() {
    let folder = Scratch::new();
    fs::create_dir(folder.0.join(".jj")).unwrap();
    let child = folder.0.join("child");
    fs::create_dir(&child).unwrap();
    let mut failures = Vec::new();
    for (name, path) in [("jj folder", &folder.0), ("child of jj", &child)] {
        let (code, out) = run(path, &["checks"]);
        if code != 2 || out != "ccjin: not a git repository\nnext: run in a colocated jj folder or a git checkout\n" {
            failures.push(format!("{name}: exit {code}, stdout {out:?}"));
        }
    }
    assert!(!has_jin(&folder.0));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn colocated_jj_reads_git_directory_and_worktree_file() {
    let repo = Scratch::fixture();
    repo.commit("fixture");
    fs::create_dir(repo.0.join(".jj")).unwrap();
    let worktree = repo.0.join("worktree");
    let output = repo.git(&["worktree", "add", "--detach", worktree.to_str().unwrap(), "HEAD"]);
    assert_eq!(output.code, Some(0), "{output:?}");
    assert!(worktree.join(".git").is_file());
    fs::create_dir(worktree.join(".jj")).unwrap();
    for (name, folder) in [("git directory", &repo.0), ("git file", &worktree)] {
        let (code, out) = run(folder, &["checks"]);
        assert_eq!(code, 0, "{name}: {out}");
    }
}

#[test]
fn plain_folder_keeps_the_git_checkout_next_step() {
    let folder = Scratch::new();
    let (code, out, _) = folder.run(&["checks"]);
    assert_eq!(code, 2);
    assert_eq!(out, "ccjin: not a git repository\nnext: run ccjin inside a git repository\n");
    assert!(!has_jin(&folder.0));
}
