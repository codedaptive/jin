use super::run_verb_support_tests::{cargo_repo, FAILING};
use super::scratch_repo::Scratch;

const LONG: &str = concat!(
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000...",
);

#[test]
fn failed_command_shows_log_tail_and_whole_output() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"sh\", \"output.sh\"]\n");
    repo.write("output.sh", "i=1\nwhile [ $i -le 27 ]; do\n  if [ $i -eq 15 ]; then printf '%0405d\\n' 0; else echo line-$i; fi\n  i=$((i+1))\ndone\nprintf '\\033[31merror-28\\033[0m\\n\\033[31m\\033[0m\\nerror-29\\nerror-30\\n'\nexit 1\n");
    repo.commit("fixture");
    let expected = ["line-11", "line-12", "line-13", "line-14", LONG, "line-16", "line-17", "line-18", "line-19", "line-20", "line-21", "line-22", "line-23", "line-24", "line-25", "line-26", "line-27", "error-28", "error-29", "error-30"];
    let (code, json, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 1, "{json} {err}");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    let check = &report["checks"][0];
    let id = check["receipt"].as_str().unwrap();
    let (code, plain, err) = repo.run(&["run"]);
    assert_eq!(code, 1, "{plain} {err}");
    let expected_plain = format!("  last 20 lines of its output:\n{}", expected.iter().map(|s| format!("    {s}\n")).collect::<String>());
    assert!(plain.contains(&expected_plain), "{plain}");
    assert!(plain.contains(&format!("  whole output: ccjin show {id} --log")), "{plain}");
    assert_eq!(check["log_tail"], serde_json::json!(expected));
    assert!(check.get("whole_output").is_none());
}

#[test]
fn silent_failed_command_has_an_empty_log_tail() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"sh\", \"-c\", \"exit 1\"]\n");
    repo.commit("fixture");
    let (code, json, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 1, "{json} {err}");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["checks"][0]["log_tail"], serde_json::json!([]));
}

#[test]
fn failed_test_is_named_without_log_tail() {
    let repo = cargo_repo(FAILING);
    let (code, plain, err) = repo.run(&["run"]);
    assert_eq!(code, 1, "{plain} {err}");
    assert!(plain.contains("t_b"), "{plain}");
    assert!(!plain.contains("  last "), "{plain}");
    let (code, json, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 1, "{json} {err}");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(report["checks"][0].get("log_tail").is_none(), "{json}");
    let id = report["checks"][0]["receipt"].as_str().unwrap();
    assert!(plain.contains(&format!("  whole output: ccjin show {id} --log")), "{plain}");
}

#[test]
fn short_log_and_deleted_log_are_reported() {
    let repo = Scratch::repo();
    repo.write("jin.toml", "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"sh\", \"output.sh\"]\n");
    repo.write("output.sh", "printf 'first\\n\\nerror\\n'\nexit 1\n");
    repo.commit("fixture");
    let (code, json, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 1, "{json} {err}");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    let check = &report["checks"][0];
    let id = check["receipt"].as_str().unwrap();
    assert_eq!(check["log_tail"], serde_json::json!(["first", "error"]));
    let (_, plain, _) = repo.run(&["run"]);
    assert!(plain.contains("  last 2 lines of its output:\n    first\n    error\n"), "{plain}");
    std::fs::remove_file(repo.0.join(format!(".jin/logs/{id}.log"))).unwrap();
    let (code, plain, err) = repo.run(&["run"]);
    assert_eq!(code, 1, "{plain} {err}");
    assert!(!plain.contains("  last "), "{plain}");
    assert!(plain.contains(&format!("  whole output: the log of receipt {id} is not on this machine: a log stays in the store of the machine that ran the check")), "{plain}");
    let (_, json, _) = repo.run(&["run", "--json"]);
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(report["checks"][0].get("log_tail").is_none(), "{json}");
}
