//! Item 35: the local record of runs and answers.
use std::fs;
use crate::support::{ccjin, new_repo, only_receipt_id, run_case, Json};

const CHECK: &str = "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\n";
const LIB: &str = "#[test] fn t_one() { assert_eq!(1 + 1, 2); }\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_35_records_runs_and_answers() {
    run_case(35, |w, c| {
        let repo = new_repo(w, "thirty-five", &[("jin.toml", CHECK), ("src/lib.rs", LIB)]);
        for answered in [false, true] {
            let run = ccjin(w, &repo, &["run", "--json"]);
            let json = Json::parse(&run.stdout).ok();
            let actual = match json.as_ref().and_then(|j| j.get("checks")) {
                Some(Json::Arr(checks)) if checks.len() == 1 => checks[0].get("answered"),
                _ => None,
            };
            c.check(run.code == Some(0) && actual == Some(&Json::Bool(answered)), &format!("run answered={answered}: {}", run.shown()));
        }
        let id = only_receipt_id(&repo, "demo");
        if id.is_empty() { return c.check(false, "one receipt exists"); }
        let receipt = receipts::read_receipt_file(&repo.join(format!("validation/jin/demo/{id}.json"))).unwrap();
        let saved = receipt.time.wall_seconds.round();
        for (calls, after) in [(2.0, false), (3.0, true)] {
            if after {
                let run = ccjin(w, &repo, &["run", "--json"]);
                let value = Json::parse(&run.stdout).ok();
                let answered = match value.as_ref().and_then(|j| j.get("checks")) {
                    Some(Json::Arr(checks)) if checks.len() == 1 => checks[0].get("answered"),
                    _ => None,
                };
                c.check(run.code == Some(0) && answered == Some(&Json::Bool(true)), &format!("third run answered: {}", run.shown()));
            }
            let stats = ccjin(w, &repo, &["stats", "--json"]);
            let value = Json::parse(&stats.stdout).ok();
            c.check(stats.code == Some(0) && value.as_ref().and_then(|j| j.get("calls")) == Some(&Json::Num(calls))
                && value.as_ref().and_then(|j| j.get("checks_run")) == Some(&Json::Num(1.0))
                && value.as_ref().and_then(|j| j.get("checks_answered")) == Some(&Json::Num(1.0))
                && value.as_ref().and_then(|j| j.get("seconds_saved")) == Some(&Json::Num(saved)), &format!("stats: {}", stats.shown()));
        }
        let log = w.home.join(".local/state/ccjin/runs.jsonl");
        let before = fs::read_to_string(&log).unwrap();
        let config = w.home.join(".config/ccjin/config.toml");
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(config, "stats = false\n").unwrap();
        let run = ccjin(w, &repo, &["run"]);
        c.check(run.code == Some(0) && fs::read_to_string(log).ok().as_deref() == Some(before.as_str()), &format!("stats switch stops recording: {}", run.shown()));
    });
}
