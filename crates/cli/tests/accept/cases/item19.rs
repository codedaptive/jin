//! Item 19: two folders run the same check and their work is merged: the receipts do not conflict. Where one passed
//! and one failed on the same code, the merged tree is `disputed`, exit 5, with the test named. A fresh run settles it
//! and its receipt names both.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::support::{ccjin, cmd_env, git, new_repo, receipt_files, receipt_id, run_case, Checks, Json, World};

const CHECK_FILE: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\n";

/// The same code passes in any folder but one whose path ends in nineteen-b: the folder is not part of the key
/// (spec s8), so both folders' receipts match the same code with different verdicts.
const LIB: &str = r#"#[cfg(test)]
mod tests {
    #[test]
    fn t_folder() {
        assert!(!env!("CARGO_MANIFEST_DIR").ends_with("nineteen-b"));
    }
}
"#;

#[test]
#[ignore = "acceptance: make accept"]
fn item_19_merged_receipts_that_disagree_are_disputed_until_a_fresh_run() {
    run_case(19, |w, c| {
        let base = new_repo(w, "nineteen", &[("jin.toml", CHECK_FILE), ("src/lib.rs", LIB)]);
        let a = clone(w, &base, "nineteen-a");
        let b = clone(w, &base, "nineteen-b");
        let ran = ccjin(w, &a, &["run"]);
        c.check(ran.code == Some(0), &format!("ccjin run in folder a exits 0 (proven), saw {}", ran.shown()));
        let ran = ccjin(w, &b, &["run"]);
        c.check(ran.code == Some(1), &format!("ccjin run in folder b exits 1 (failed), saw {}", ran.shown()));
        let ids: Vec<String> = [&a, &b].iter().flat_map(|dir| ids_in(dir)).collect();
        c.check(ids.len() == 2, &format!("one receipt in each folder, saw {ids:?}"));
        for dir in [&a, &b] {
            git(w, dir, &["add", "-A"]);
            git(w, dir, &["commit", "-q", "--allow-empty", "-m", "receipts"]);
        }
        let status = ccjin(w, &a, &["status"]);
        c.check(status.code == Some(0), &format!("before the merge ccjin status in a exits 0, saw {}", status.shown()));

        let merged = merge(w, &a, &b);
        c.check(merged.is_ok(), &format!("git pull of b into a exits 0 with no conflict, saw {merged:?}"));
        let now = ids_in(&a);
        let both = ids.iter().all(|id| now.contains(id));
        c.check(both && !ids.is_empty(), &format!("both receipts {ids:?} are in a after the merge, saw {now:?}"));

        let status = ccjin(w, &a, &["status"]);
        let disputed = status.code == Some(5) && status.stdout.contains("disputed");
        c.check(disputed, &format!("after the merge ccjin status exits 5 and says disputed, saw {}", status.shown()));
        c.check(status.stdout.contains("t_folder"), &format!("ccjin status names t_folder, saw {}", status.shown()));
        settled(c, w, &a, &now);
    });
}

/// `ccjin run --fresh` in a passes, and the one new receipt's `replaces` and `settles` name both receipts `before`.
fn settled(c: &mut Checks, w: &World, a: &Path, before: &[String]) {
    let ran = ccjin(w, a, &["run", "--fresh"]);
    c.check(ran.code == Some(0), &format!("ccjin run --fresh in a exits 0 (proven), saw {}", ran.shown()));
    let new: Vec<_> = receipt_files(a, "demo").into_iter().filter(|f| !before.contains(&receipt_id(f))).collect();
    let [file] = new.as_slice() else {
        return c.check(false, &format!("one new receipt beside {before:?} after the fresh run, saw {new:?}"));
    };
    let json = Json::parse(&fs::read_to_string(file).unwrap_or_default());
    let replaces: Vec<String> = match json.as_ref().ok().and_then(|j| j.get("replaces")) {
        Some(value) => value.strings().into_iter().map(str::to_string).collect(),
        None => Vec::new(),
    };
    let names_both = before.len() == 2 && before.iter().all(|id| replaces.contains(id));
    let id = receipt_id(file);
    c.check(names_both, &format!("receipt {id}'s replaces names both {before:?}, saw {replaces:?}"));
    let settles: Vec<String> = match json.as_ref().ok().and_then(|j| j.get("settles")) {
        Some(value) => value.strings().into_iter().map(str::to_string).collect(),
        None => Vec::new(),
    };
    let names_both = before.len() == 2 && settles.len() == 2 && before.iter().all(|id| settles.contains(id));
    c.check(names_both, &format!("receipt {id}'s settles names both {before:?}, saw {settles:?}"));
}

/// Clones `base` into `w.root/<name>` and gives the clone a committer: a clone does not copy the local config.
fn clone(w: &World, base: &Path, name: &str) -> PathBuf {
    let dir = w.root.join(name);
    git(w, &w.root, &["clone", "-q", &base.to_string_lossy(), &dir.to_string_lossy()]);
    git(w, &dir, &["config", "user.name", "ccjin accept"]);
    git(w, &dir, &["config", "user.email", "accept@ccjin.invalid"]);
    git(w, &dir, &["config", "commit.gpgsign", "false"]);
    dir
}

/// `git pull --no-rebase --no-edit <b> main` in `a`: Ok, or git's exit code and output.
fn merge(w: &World, a: &Path, b: &Path) -> Result<(), String> {
    let mut cmd = Command::new("git");
    cmd.args(["pull", "-q", "--no-rebase", "--no-edit", &b.to_string_lossy(), "main"]).current_dir(a);
    cmd_env(w, &mut cmd);
    let out = cmd.output().map_err(|e| format!("start git pull: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Err(format!("exit {:?}: {}", out.status.code(), said.chars().take(200).collect::<String>()))
}

/// The ids of the receipts in `dir`'s validation/jin/demo/.
fn ids_in(dir: &Path) -> Vec<String> {
    receipt_files(dir, "demo").iter().map(|f| receipt_id(f)).collect()
}
