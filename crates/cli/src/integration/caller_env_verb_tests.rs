use std::fs;

use super::scratch_repo::Scratch;
use serde_json::{json, Value};

const A: &str = "model-folder-alpha-wo158";
const B: &str = "model-folder-bravo-wo158";

struct Env(&'static str);

impl Env {
    fn set(&self, value: Option<&str>) {
        match value {
            Some(value) => std::env::set_var(self.0, value),
            None => std::env::remove_var(self.0),
        }
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        std::env::remove_var(self.0);
    }
}

fn fixture(name: &str, named: bool) -> Scratch {
    let repo = Scratch::repo();
    write_check(&repo, name, named);
    repo.write("src/a.txt", "one\n");
    repo.write(".gitignore", "/.jin/\n");
    repo.commit("fixture");
    repo
}

fn write_check(repo: &Scratch, name: &str, named: bool) {
    let caller = if named { format!("caller_env = [{name:?}]\n") } else { String::new() };
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"git\", \"--version\"]\ncovers = [\"src\"]\n{caller}"
    ));
}

fn output(repo: &Scratch, args: &[&str], expected: u8) -> String {
    let (code, out, err) = repo.run(args);
    assert_eq!(code, expected, "{out} {err}");
    assert!(!out.contains(A) && !out.contains(B), "value leaked: {out}");
    out
}

fn report(repo: &Scratch, args: &[&str], expected: u8) -> Value {
    serde_json::from_str(&output(repo, args, expected)).unwrap()
}

macro_rules! run_cases {
    ($( $test:ident: $before:expr, $after:expr, $initially_named:expr, $answered:expr, $differs:expr; )*) => {
        $(
            #[test]
            fn $test() {
                let env = Env(concat!("JIN_WO158_", stringify!($test)));
                env.set($before);
                let repo = fixture(env.0, $initially_named);
                let first = report(&repo, &["run", "--json"], 0);
                assert_eq!(first["checks"][0]["answered"], false, "{first}");
                if !$initially_named {
                    write_check(&repo, env.0, true);
                    repo.commit("name caller variable");
                }
                env.set($after);
                let next = report(&repo, &["run", "--json"], 0);
                assert_eq!(next["checks"][0]["answered"], $answered, "{next}");
                let names: Vec<&str> = if $differs { vec![env.0] } else { vec![] };
                assert_eq!(next["checks"][0]["caller_env"], json!(names), "{next}");
            }
        )*
    };
}

run_cases! {
    run_unset_again: None, None, true, true, false;
    run_unset_to_set: None, Some(A), true, false, true;
    run_same_value: Some(A), Some(A), true, true, false;
    run_changed_value: Some(A), Some(B), true, false, true;
    run_set_to_unset: Some(A), None, true, false, true;
    run_unset_to_empty: None, Some(""), true, false, true;
    run_first_naming: None, None, false, false, true;
}

#[test]
fn run_newest_receipt_governs() {
    let env = Env("JIN_WO158_NEWEST");
    env.set(Some(A));
    let repo = fixture(env.0, true);
    report(&repo, &["run", "--json"], 0);
    env.set(Some(B));
    let second = report(&repo, &["run", "--json"], 0);
    assert_eq!(second["checks"][0]["answered"], false, "{second}");
    env.set(Some(A));
    let third = report(&repo, &["run", "--json"], 0);
    assert_eq!(third["checks"][0]["answered"], false, "{third}");
    assert_eq!(third["checks"][0]["caller_env"], json!([env.0]), "{third}");
}

#[test]
fn run_records_hash_without_value() {
    let env = Env("JIN_WO158_RECEIPT_HASH");
    env.set(Some(A));
    let repo = fixture(env.0, true);
    report(&repo, &["run", "--json"], 0);
    let path = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "json")).unwrap();
    let text = fs::read_to_string(path).unwrap();
    assert!(!text.contains(A), "value leaked: {text}");
    let receipt: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(receipt["code"]["caller_env"][env.0], "ea6c0f25f505d654", "{receipt}");
}

#[test]
fn run_records_unset_as_null() {
    let env = Env("JIN_WO158_RECEIPT_UNSET");
    env.set(None);
    let repo = fixture(env.0, true);
    report(&repo, &["run", "--json"], 0);
    let path = fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "json")).unwrap();
    let receipt: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    assert_eq!(receipt["code"]["caller_env"].get(env.0), Some(&Value::Null), "{receipt}");
}

#[test]
fn changed_names_are_sorted() {
    let a = Env("JIN_WO158_SORT_A");
    let z = Env("JIN_WO158_SORT_Z");
    a.set(Some(A));
    z.set(Some(A));
    let repo = fixture(a.0, false);
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = [\"git\", \"--version\"]\ncovers = [\"src\"]\ncaller_env = [{:?}, {:?}]\n", z.0, a.0
    ));
    repo.commit("name variables");
    report(&repo, &["run", "--json"], 0);
    a.set(Some(B));
    z.set(Some(B));
    let status = report(&repo, &["status", "--json"], 6);
    assert_eq!(status["checks"][0]["caller_env"], json!([a.0, z.0]), "{status}");
    let run = report(&repo, &["run", "--json"], 0);
    assert_eq!(run["checks"][0]["caller_env"], json!([a.0, z.0]), "{run}");
}

#[test]
fn run_plain_names_changed_variable() {
    let env = Env("JIN_WO158_RUN_PLAIN");
    env.set(Some(A));
    let repo = fixture(env.0, true);
    output(&repo, &["run"], 0);
    env.set(Some(B));
    let out = output(&repo, &["run"], 0);
    assert!(out.lines().any(|line| line.starts_with("demo ") && line.contains(&format!("caller_env differs: {}", env.0))), "{out}");
}

#[test]
fn status_names_changed_variable() {
    let env = Env("JIN_WO158_STATUS");
    env.set(Some(A));
    let repo = fixture(env.0, true);
    let run = report(&repo, &["run", "--json"], 0);
    let id = run["checks"][0]["receipt"].as_str().unwrap();
    let status = report(&repo, &["status", "--json"], 0);
    assert_eq!(status["checks"][0]["verdict"], "proven", "{status}");
    env.set(Some(B));
    let reason = format!("caller_env differs since receipt {id}: {}", env.0);
    let status = report(&repo, &["status", "--json"], 6);
    assert_eq!(status["checks"][0]["verdict"], "unproven", "{status}");
    assert_eq!(status["checks"][0]["caller_env"], json!([env.0]), "{status}");
    assert_eq!(status["checks"][0]["reason"], reason, "{status}");
    let plain = output(&repo, &["status"], 6);
    assert!(plain.contains(&reason), "{plain}");
}

#[test]
fn anywhere_uses_recorded_values() {
    let env = Env("JIN_WO158_ANYWHERE");
    env.set(Some(A));
    let repo = fixture(env.0, true);
    report(&repo, &["run", "--json"], 0);
    env.set(Some(B));
    let status = report(&repo, &["status", "--anywhere", "--json"], 0);
    assert_eq!(status["checks"][0]["verdict"], "proven", "{status}");
    let run = report(&repo, &["run", "--anywhere", "--json"], 0);
    assert_eq!(run["checks"][0]["answered"], true, "{run}");
}

#[test]
fn proven_head_ignores_current_values() {
    let env = Env("JIN_WO158_PROVEN");
    env.set(Some(A));
    let repo = fixture(env.0, true);
    report(&repo, &["run", "--json"], 0);
    repo.commit("receipt");
    env.set(Some(B));
    let out = output(&repo, &["proven", "HEAD"], 0);
    assert!(out.contains("proven"), "{out}");
}
