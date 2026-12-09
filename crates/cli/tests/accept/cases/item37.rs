//! Item 37: command checks report parsed counts or explicitly say not counted.
use std::fs;
use crate::support::{cargo_runs, ccjin, new_repo, receipt_files, run_case, Json};

#[test]
#[ignore = "acceptance: make accept"]
fn item_37_command_checks_count_results_or_say_not_counted() {
    run_case(37, |w, c| {
        for (name, body, expected, code) in [
            ("passing", "#[test] fn t_command() {}\n", "passed", 0),
            ("failing", "#[test] fn t_command() { panic!(\"failed once\"); }\n", "failed", 1),
        ] {
            let check = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";
            let repo = new_repo(w, name, &[("jin.toml", check), ("src/lib.rs", body)]);
            let before = cargo_runs(w);
            let run = ccjin(w, &repo, &["run", "--json"]);
            let files = receipt_files(&repo, "demo");
            c.check(run.code == Some(code) && files.len() == 1 && cargo_runs(w) == before + 1, &format!("{name} exits {code}, runs cargo once and writes one receipt: {}", run.shown()));
            if files.len() != 1 { continue; }
            let receipt = Json::parse(&fs::read_to_string(&files[0]).unwrap()).unwrap();
            let report = Json::parse(&run.stdout).unwrap();
            let report_test = match report.get("checks") { Some(Json::Arr(checks)) if checks.len() == 1 => checks[0].get("tests"), _ => None };
            c.check(receipt.get("tests").and_then(|t| t.get(expected)) == Some(&Json::Num(1.0)) && report_test.and_then(|t| t.get(expected)) == Some(&Json::Num(1.0)), &format!("{name} counts one {expected}: {receipt:?}; {}", run.shown()));
            if name == "failing" {
                c.check(receipt.get("tests").is_some_and(|t| t.strings().iter().any(|s| s.contains("t_command"))) && receipt.get("flaky").is_none_or(|v| v.strings().is_empty()), &format!("failing test named and not flaky: {receipt:?}"));
            }
        }
        let check = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"cargo --version\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";
        let repo = new_repo(w, "uncounted", &[("jin.toml", check), ("src/lib.rs", "pub fn a() {}\n")]);
        let plain = ccjin(w, &repo, &["run"]);
        let files = receipt_files(&repo, "demo");
        c.check(plain.code == Some(0) && plain.stdout.lines().any(|line| line.starts_with("demo  command  proven  not counted")) && files.len() == 1, &format!("plain reports not counted: {}", plain.shown()));
        if files.len() != 1 { return; }
        let receipt = Json::parse(&fs::read_to_string(&files[0]).unwrap()).unwrap();
        let tests = receipt.get("tests");
        c.check(tests.and_then(|t| t.get("not_counted")) == Some(&Json::Bool(true)) && ["passed", "failed", "skipped"].iter().all(|key| tests.and_then(|t| t.get(key)).is_none()), &format!("receipt has not_counted and no counts: {receipt:?}"));
        let run = ccjin(w, &repo, &["run", "--json"]);
        let report = Json::parse(&run.stdout).unwrap();
        let tests = match report.get("checks") { Some(Json::Arr(checks)) if checks.len() == 1 => checks[0].get("tests"), _ => None };
        c.check(tests == Some(&Json::Obj(vec![("not_counted".into(), Json::Bool(true))])), &format!("JSON reports only not_counted: {}", run.shown()));
    });
}
