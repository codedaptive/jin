use std::fs;
use std::process::Command;

use crate::support::{ccjin, cmd_env, git, new_repo, run_case, snapshot, write_file, Json};

const CHECK: &str = "receipts = \"local\"\n[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\n";
const UNION: &str = "validation/jin/**/runs.log merge=union";

#[test]
#[ignore = "acceptance: make accept"]
fn item_42_local_receipts_and_mergeable_run_logs() {
    run_case(42, |w, c| {
        let repo = new_repo(w, "forty-two", &[
            ("jin.toml", CHECK), ("src/lib.rs", ""), (".gitignore", "target/\nout/\n.jin/\n"),
        ]);
        let init = ccjin(w, &repo, &["init", "--no-learn"]);
        let attrs = fs::read_to_string(repo.join(".gitattributes")).unwrap_or_default();
        c.check(init.code == Some(0) && attrs.lines().any(|line| line == UNION),
            &format!("init installs the union merge line: {}, {attrs:?}", init.shown()));
        git(w, &repo, &["add", "-A"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "init"]);
        let first = ccjin(w, &repo, &["run", "--json"]);
        c.check(first.code == Some(0), &format!("first run succeeds: {}", first.shown()));
        let path = repo.join("validation/jin/demo/runs.log");
        let log = fs::read_to_string(&path).unwrap_or_default();
        let files = snapshot(&repo.join("validation/jin"));
        c.check(files.keys().all(|name| name == ".gitkeep" || name == "demo/runs.log") && !log.is_empty(),
            &format!("only the run log, no receipt or test list: {files:?}"));
        let fields: Vec<_> = log.split_whitespace().collect();
        let parts = log.lines().count() == 1 && fields.len() >= 10
            && fields.first().is_some_and(|s| s.len() == 20 && s.ends_with('Z'))
            && fields.iter().any(|s| *s == "tests=uncounted" || s.starts_with("passed="))
            && ["wall=", "cpu=", "code=", "commit=", "ccjin=", "receipt="]
                .iter().all(|prefix| fields.iter().any(|field| field.starts_with(prefix)));
        c.check(parts, &format!("the run log has all specified fields: {log:?}"));
        let again = ccjin(w, &repo, &["run", "--json"]);
        let json = Json::parse(&again.stdout).ok();
        let answered = match json.as_ref().and_then(|v| v.get("checks")) {
            Some(Json::Arr(checks)) => checks.first().and_then(|v| v.get("answered")) == Some(&Json::Bool(true)),
            _ => false,
        };
        c.check(again.code == Some(0) && answered && fs::read_to_string(&path).unwrap_or_default() == log,
            &format!("second run answers without changing log: {}", again.shown()));
        let fresh = ccjin(w, &repo, &["run", "--fresh"]);
        c.check(fresh.code == Some(0) && fs::read_to_string(&path).unwrap_or_default().lines().count() == 1,
            &format!("fresh run replaces the platform line: {}", fresh.shown()));
        let status = ccjin(w, &repo, &["status", "--json"]);
        let json = Json::parse(&status.stdout).ok();
        let proven = match json.as_ref().and_then(|v| v.get("checks")) {
            Some(Json::Arr(checks)) => checks.first().is_some_and(|check| {
                check.get("id").and_then(Json::as_str) == Some("demo")
                    && check.get("verdict").and_then(Json::as_str) == Some("proven")
                    && check.get("in_store_only") == Some(&Json::Bool(false))
            }),
            _ => false,
        };
        c.check(status.code == Some(0) && proven, &format!("status is proven: {}", status.shown()));
        let proven = ccjin(w, &repo, &["proven", "HEAD"]);
        c.check(proven.code == Some(0) && proven.stdout.lines().any(|l| l.contains("demo") && l.ends_with("local proof")),
            &format!("HEAD has local proof: {}", proven.shown()));
        let clone = w.root.join("forty-two-clone");
        git(w, &w.root, &["clone", "-q", &repo.to_string_lossy(), &clone.to_string_lossy()]);
        let absent = ccjin(w, &clone, &["proven", "HEAD"]);
        c.check(absent.code == Some(6) && absent.stdout.contains("unproven"),
            &format!("fresh clone is unproven: {}", absent.shown()));
        fs::remove_dir_all(repo.join(".jin")).unwrap();
        let rerun = ccjin(w, &repo, &["run", "--json"]);
        let json = Json::parse(&rerun.stdout).ok();
        let ran = match json.as_ref().and_then(|v| v.get("checks")) {
            Some(Json::Arr(checks)) => checks.first().and_then(|v| v.get("answered")) == Some(&Json::Bool(false)),
            _ => false,
        };
        c.check(rerun.code == Some(0) && ran, &format!("removing the store runs the check: {}", rerun.shown()));
        git(w, &repo, &["add", "validation/jin"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "base log"]);
        git(w, &repo, &["checkout", "-q", "-b", "side"]);
        write_file(&repo, "side.txt", "side\n");
        git(w, &repo, &["add", "side.txt"]);
        git(w, &repo, &["commit", "-q", "-m", "side"]);
        let side = ccjin(w, &repo, &["run", "--fresh"]);
        let side_log = fs::read_to_string(&path).unwrap_or_default();
        git(w, &repo, &["add", "validation/jin"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "side log"]);
        git(w, &repo, &["checkout", "-q", "main"]);
        write_file(&repo, "main.txt", "main\n");
        git(w, &repo, &["add", "main.txt"]);
        git(w, &repo, &["commit", "-q", "-m", "main"]);
        let main = ccjin(w, &repo, &["run", "--fresh"]);
        let main_log = fs::read_to_string(&path).unwrap_or_default();
        git(w, &repo, &["add", "validation/jin"]);
        git(w, &repo, &["commit", "-q", "--allow-empty", "-m", "main log"]);
        let mut merge = Command::new("git");
        merge.args(["merge", "--no-edit", "side"]).current_dir(&repo);
        cmd_env(w, &mut merge);
        let merged = merge.output().unwrap();
        let combined = fs::read_to_string(&path).unwrap_or_default();
        c.check(side.code == Some(0) && main.code == Some(0) && merged.status.success()
            && !side_log.is_empty() && side_log != main_log
            && combined.contains(side_log.trim()) && combined.contains(main_log.trim()),
            &format!("both branch run lines survive an unconflicted merge: {:?}, {combined:?}", merged.status.code()));
        write_file(&repo, "sub/jin.toml", &CHECK.replace("\"demo\"", "\"nested\""));
        git(w, &repo, &["add", "sub/jin.toml"]);
        let nested = ccjin(w, &repo, &["checks", "--json"]);
        let json = Json::parse(&nested.stdout).ok();
        let fixed = match json.as_ref().and_then(|v| v.get("problems")) {
            Some(Json::Arr(problems)) => problems.iter().any(|p| {
                p.get("file").and_then(Json::as_str) == Some("sub/jin.toml")
                    && p.get("what").and_then(Json::as_str).is_some_and(|s| s.contains("receipts"))
                    && p.get("fix").and_then(Json::as_str).is_some_and(|s| !s.is_empty())
            }),
            _ => false,
        };
        c.check(nested.code == Some(2) && fixed,
            &format!("nested receipts setting is refused with a fix: {}", nested.shown()));
    });
}
