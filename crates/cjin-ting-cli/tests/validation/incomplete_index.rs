// codechi:test validation
#![cfg(unix)]

use crate::real_ccting::{git, outside_any_index, private_ccting, ScratchDaemon};
use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const CAP: Duration = Duration::from_secs(90);
const PAUSE: Duration = Duration::from_millis(250);
const FILES_PER_COMMIT: usize = 150;
const READ: [&str; 8] =
    ["initialized", "version", "rebuildInProgress", "state", "pendingChanges", "reindexRecommended", "filesNeedingReindex", "completeness"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Seen {
    NoIndex,
    Unreadable,
    Building,
    Stale,
    StaleIncomplete,
    IncompleteIdle,
    Failed,
    Complete,
    Unknown,
}

struct Raw {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

enum Event {
    NewFolder(&'static str),
    BaseMove(&'static str),
}

fn ask(wrapper: &Path, args: &[&str], top: &Path) -> Raw {
    let output = Command::new(wrapper).args(args).arg(top).output().unwrap();
    Raw {
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn status(wrapper: &Path, top: &Path) -> Raw {
    ask(wrapper, &["status", "--json"], top)
}

fn tests(wrapper: &Path, top: &Path) -> Raw {
    ask(wrapper, &["tests", "--json", "-p"], top)
}

fn seen(raw: &Raw) -> Seen {
    if raw.stderr.contains("Ting not initialized in ") {
        return Seen::NoIndex;
    }
    let Ok(v) = serde_json::from_str::<Value>(&raw.stdout) else { return Seen::Unknown };
    if raw.code != Some(0) || !v.is_object() {
        return Seen::Unknown;
    }
    if v["initialized"] == false {
        return Seen::NoIndex;
    }
    let layer = v["layerBuild"]["state"].as_str();
    let names = v.get("notReadInTime").filter(|parts| !parts.is_null()).map(|parts| parts.as_array().filter(|parts| parts.iter().all(Value::is_string)));
    if matches!(names, Some(None)) || !matches!(v["version"], Value::String(_) | Value::Null) || !matches!(v["initialized"], Value::Null | Value::Bool(true)) {
        return Seen::Unknown;
    }
    let is_late = |name: &str| {
        let indexed = matches!(name, "state" | "reindexRecommended" | "filesNeedingReindex");
        names.flatten().is_some_and(|parts| parts.iter().filter_map(Value::as_str).any(|part| {
            part == name || (indexed && (part == "index" || part.strip_prefix("index.") == Some(name)))
        }))
    };
    let counts = ["added", "modified", "removed"].map(|key| v["pendingChanges"][key].as_u64());
    let (rebuild, recommended, files) = (&v["rebuildInProgress"], &v["index"]["reindexRecommended"], &v["index"]["filesNeedingReindex"]);
    let left_out = [
        ("initialized", v["initialized"].is_null()),
        ("version", v["version"].is_null()),
        ("rebuildInProgress", rebuild.is_null()),
        ("state", v["index"]["state"].is_null()),
        ("pendingChanges", counts.contains(&None)),
        ("reindexRecommended", recommended.is_null()),
        ("filesNeedingReindex", files.is_null()),
    ];
    if left_out.iter().any(|(name, absent)| *absent && !is_late(name)) {
        return Seen::Unreadable;
    }
    let job_form_unread = |job: &str| {
        !v[job].is_null() && (v[job]["state"].as_str().is_none() || (!v[job]["queuePlace"].is_null() && v[job]["queuePlace"].as_u64().is_none()))
    };
    if job_form_unread("layerBuild") || job_form_unread("indexSync") {
        return Seen::Unreadable;
    }
    let state = v["index"]["state"].as_str();
    if !v["index"]["state"].is_null() && state.is_none() {
        return Seen::Unknown;
    }
    if matches!(v["indexSync"]["state"].as_str(), Some("queued" | "running"))
        || v["indexJob"] == "rebuildingOrRemoving"
        || matches!(layer, Some("queued" | "running"))
        || (!is_late("rebuildInProgress") && v["rebuildInProgress"] == true)
        || (!is_late("state") && state == Some("indexing"))
    {
        return Seen::Building;
    }
    if layer.is_some_and(|layer| !matches!(layer, "built" | "partial")) {
        let pending = !is_late("pendingChanges") && counts.iter().flatten().any(|n| *n > 0);
        let formed = (is_late("rebuildInProgress") || rebuild.is_boolean())
            && (is_late("reindexRecommended") || recommended.is_boolean())
            && (is_late("filesNeedingReindex") || files.is_u64());
        let reindex = formed
            && ((!is_late("filesNeedingReindex") && files.as_u64().is_some_and(|n| n > 0))
                || (!is_late("reindexRecommended") && *recommended == true));
        return match (pending || reindex, layer) {
            (true, _) => Seen::Stale,
            (false, Some("failed")) => Seen::Failed,
            (false, _) => Seen::Building,
        };
    }
    if !matches!(state, Some("partial" | "complete")) {
        return Seen::Unknown;
    }
    let late = READ.iter().copied().any(is_late);
    let (needing, recommended) = (files.as_u64(), recommended.as_bool());
    let (Some(needing), Some(recommended), [Some(added), Some(modified), Some(removed)]) = (needing, recommended, counts) else {
        return Seen::Unknown;
    };
    if late || v["rebuildInProgress"].is_null() || v["initialized"].is_null() || !v["version"].is_string() {
        return Seen::Unknown;
    }
    let stale = added + modified + removed > 0 || needing > 0 || recommended;
    let incomplete = state == Some("partial")
        || layer == Some("partial")
        || v.get("completeness").is_some_and(|c| c["complete"] != true);
    match (stale, incomplete) {
        (true, true) => Seen::StaleIncomplete,
        (true, false) => Seen::Stale,
        (false, true) => Seen::IncompleteIdle,
        (false, false) => Seen::Complete,
    }
}

fn tests_incomplete_index(raw: &Raw) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(&raw.stdout) else { return false };
    raw.code == Some(0)
        && v["completeness"]["complete"] != true
        && v["completeness"]["reasons"].as_array().is_some_and(|r| r.iter().any(|x| x["kind"] == "incomplete-index"))
}

fn tests_complete(raw: &Raw) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(&raw.stdout) else { return false };
    let (complete, reasons) = (&v["completeness"]["complete"], &v["completeness"]["reasons"]);
    raw.code == Some(0)
        && v["tests"].is_array()
        && (*complete == true || (complete.is_null() && (reasons.is_null() || reasons.as_array().is_some_and(Vec::is_empty))))
}

fn ready_fits(seen: Seen, answer: &Result<(), NotReady>) -> bool {
    matches!(
        (seen, answer),
        (Seen::Unknown, Err(_))
            | (Seen::NoIndex, Err(NotReady::NoIndex))
            | (Seen::Unreadable, Err(NotReady::Incomplete(_)))
            | (Seen::Building, Err(NotReady::NotYet(_)))
            | (Seen::Stale, Err(NotReady::Stale(_)))
            | (Seen::StaleIncomplete, Err(NotReady::Stale(_) | NotReady::Incomplete(_)))
            | (Seen::IncompleteIdle, Err(NotReady::Incomplete(_)))
            | (Seen::Failed, Err(NotReady::Failed(_)))
            | (Seen::Complete, Ok(()))
    )
}

fn brief(raw: &Raw) -> String {
    match serde_json::from_str::<Value>(&raw.stdout) {
        Ok(v) if v.is_object() => format!(
            "exit {:?} index.state={} rebuild={} indexSync={} indexJob={} layer={} pending={} needing={} recommended={}",
            raw.code, v["index"]["state"], v["rebuildInProgress"], v["indexSync"]["state"], v["indexJob"],
            v["layerBuild"]["state"], v["pendingChanges"], v["index"]["filesNeedingReindex"],
            v["index"]["reindexRecommended"],
        ),
        _ => format!("exit {:?} stdout={:.200} stderr={:.200}", raw.code, raw.stdout.trim(), raw.stderr.trim()),
    }
}

fn tests_answer(raw: &Raw) -> String {
    format!("exit {:?} stdout {} stderr {}", raw.code, raw.stdout.trim(), raw.stderr.trim())
}

fn write_crate(repo: &Path, name: &str) {
    let src = repo.join("crates").join(name).join("src");
    std::fs::create_dir_all(&src).unwrap();
    let manifest = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    std::fs::write(repo.join("crates").join(name).join("Cargo.toml"), manifest).unwrap();
    let mut lib = String::new();
    for n in 0..FILES_PER_COMMIT {
        writeln!(lib, "pub mod m{n};").unwrap();
        let body = format!("pub fn f{n}() -> usize {{ {n} }}\n#[cfg(test)]\nmod tests {{\n    #[test]\n    fn {name}_t{n}() {{ assert_eq!(super::f{n}(), {n}); }}\n}}\n");
        std::fs::write(src.join(format!("m{n}.rs")), body).unwrap();
    }
    std::fs::write(src.join("lib.rs"), lib).unwrap();
}

fn commit_crate(repo: &Path, name: &str) {
    write_crate(repo, name);
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-m", name]);
}

fn fixture(temp: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let repo = temp.join("repo");
    let home = temp.join("home");
    let state = temp.join("ting");
    for folder in [&repo, &home, &state] {
        std::fs::create_dir(folder).unwrap();
    }
    git(&repo, &["init", "-b", "main"]);
    git(&repo, &["config", "user.name", "Fixture"]);
    git(&repo, &["config", "user.email", "fixture@example.invalid"]);
    std::fs::write(repo.join(".git/info/exclude"), ".ccting/\n").unwrap();
    commit_crate(&repo, "ka");
    git(&repo, &["checkout", "-b", "kb"]);
    commit_crate(&repo, "kb");
    git(&repo, &["checkout", "-b", "kc"]);
    commit_crate(&repo, "kc");
    git(&repo, &["checkout", "main"]);
    (repo, home, state)
}

fn observe(wrapper: &Path, top: &Path, acting: bool, log: &mut String, failures: &mut Vec<String>, row: &str) -> bool {
    let started = Instant::now();
    let ms = |at: Instant| at.duration_since(started).as_millis();
    let ting = CliTing::new(wrapper, top);
    let mut idle_seen = false;
    let first = status(wrapper, top);
    writeln!(log, "first raw status: exit {:?}\n{}\n{}", first.code, first.stdout.trim(), first.stderr.trim()).unwrap();
    if acting {
        let before = (status(wrapper, top), tests(wrapper, top));
        let at = Instant::now();
        let listed = ting.test_files(&BTreeSet::new()).map(|files| files.len());
        let took = at.elapsed().as_millis();
        let after = (status(wrapper, top), tests(wrapper, top));
        let pair = (seen(&before.0), seen(&after.0));
        writeln!(log, "{} ms test_files -> {listed:?} in {took} ms; status {pair:?}; tests before {}; tests after {}",
            ms(at), tests_answer(&before.1), tests_answer(&after.1)).unwrap();
        idle_seen |= pair.0 == Seen::IncompleteIdle || pair.1 == Seen::IncompleteIdle;
        if pair == (Seen::IncompleteIdle, Seen::IncompleteIdle)
            && tests_incomplete_index(&before.1)
            && tests_incomplete_index(&after.1)
            && !matches!(listed, Err(TingError::NotReady(NotReady::Incomplete(_) | NotReady::CutShort(_))))
        {
            failures.push(format!("{row}: incomplete idle index (status and tests agree), test_files answered {listed:?}"));
        }
        let before = status(wrapper, top);
        let at = Instant::now();
        let waited = ting.await_ready(at + CAP, &BTreeSet::new());
        let after = status(wrapper, top);
        let pair = (seen(&before), seen(&after));
        writeln!(log, "{} ms await_ready(+{} s) -> {waited:?} in {} ms; status {pair:?}; before {}; after {}",
            ms(at), CAP.as_secs(), at.elapsed().as_millis(), brief(&before), brief(&after)).unwrap();
        idle_seen |= pair.0 == Seen::IncompleteIdle || pair.1 == Seen::IncompleteIdle;
        if pair == (Seen::IncompleteIdle, Seen::IncompleteIdle) && !matches!(waited, Err(NotReady::Incomplete(_))) {
            failures.push(format!("{row}: incomplete idle index before and after, await_ready answered {waited:?}"));
        }
        if pair == (Seen::Building, Seen::Building) && matches!(waited, Ok(()) | Err(NotReady::Incomplete(_))) {
            failures.push(format!("{row}: Ting reports building before and after, await_ready answered {waited:?}: {}", brief(&after)));
        }
    }
    loop {
        let before = status(wrapper, top);
        let at = Instant::now();
        let answer = ting.ready();
        let took = at.elapsed().as_millis();
        let after = status(wrapper, top);
        let listing = tests(wrapper, top);
        let pair = (seen(&before), seen(&after));
        writeln!(log, "{} ms ready -> {answer:?} in {took} ms; status {pair:?} {}; tests {}",
            ms(at), brief(&after), tests_answer(&listing)).unwrap();
        idle_seen |= pair.0 == Seen::IncompleteIdle || pair.1 == Seen::IncompleteIdle;
        if pair.0 == pair.1 && !ready_fits(pair.0, &answer) {
            failures.push(format!("{row}: status {:?} before and after, ready answered {answer:?}: {}", pair.0, brief(&after)));
        }
        if pair.1 == Seen::Complete && tests_complete(&listing) {
            writeln!(log, "complete after {} ms", started.elapsed().as_millis()).unwrap();
            break;
        }
        if started.elapsed() >= CAP {
            writeln!(log, "not complete within the cap of {} s; last raw status:\n{}\n{}", CAP.as_secs(), after.stdout.trim(), after.stderr.trim()).unwrap();
            break;
        }
        std::thread::sleep(PAUSE);
    }
    if acting {
        let at = Instant::now();
        let fresh = ting.check_fresh(Instant::now() + Duration::from_secs(300), &BTreeSet::new());
        let after = status(wrapper, top);
        writeln!(log, "{} ms check_fresh -> {fresh:?} in {} ms; status after {:?}: {}",
            ms(at), at.elapsed().as_millis(), seen(&after), brief(&after)).unwrap();
    }
    idle_seen
}

#[test]
fn incomplete_idle_index_after_new_folder_and_base_move() {
    let (_temp, scratch) = outside_any_index();
    let (repo, home, state) = fixture(&scratch);
    let (wrapper, init) = private_ccting(&scratch, &home, &state, &repo);
    let _daemon = ScratchDaemon(wrapper.clone());
    let (status, stderr) = init.run().unwrap_or_else(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            panic!("ccting is not installed (PATH or CJIN_CCTING): this validation measured nothing");
        }
        panic!("ccting could not index a scratch repository: {error}");
    });
    assert!(status.success(), "ccting could not index a scratch repository: {stderr}");

    let records = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("incomplete_index");
    std::fs::create_dir_all(&records).unwrap();
    let mut failures = Vec::new();
    let mut observed = BTreeSet::new();
    for (row, scenario, event, acting) in [
        ("new-folder-quiet", "new folder", Event::NewFolder("wt-quiet"), false),
        ("new-folder-acting", "new folder", Event::NewFolder("wt-acting"), true),
        ("base-move-quiet", "base move", Event::BaseMove("kb"), false),
        ("base-move-acting", "base move", Event::BaseMove("kc"), true),
    ] {
        let top = match event {
            Event::NewFolder(name) => {
                let folder = scratch.join(name);
                git(&repo, &["worktree", "add", "--detach", folder.to_str().unwrap(), "main"]);
                folder
            }
            Event::BaseMove(branch) => {
                git(&repo, &["merge", "--ff-only", branch]);
                repo.clone()
            }
        };
        let mut log = format!("row {row} ({scenario}, Jin {}), top {}\n", if acting { "acting" } else { "only reading" }, top.display());
        if observe(&wrapper, &top, acting, &mut log, &mut failures, row) {
            observed.insert(scenario);
        }
        let file = records.join(format!("{row}.txt"));
        std::fs::write(&file, &log).unwrap();
        eprintln!("{log}record: {}", file.display());
    }
    let verdict = verdict(failures, &observed, &["new folder", "base move"]);
    let summary = summary(&verdict);
    std::fs::write(records.join("summary.txt"), &summary).unwrap();
    eprintln!("{summary}");
    assert!(verdict.failures.is_empty(), "{summary}\nrecords: {}", records.display());
}

#[derive(Debug, PartialEq, Eq)]
struct Verdict {
    failures: Vec<String>,
    inconclusive: Vec<&'static str>,
}

fn verdict(failures: Vec<String>, observed: &BTreeSet<&'static str>, scenarios: &[&'static str]) -> Verdict {
    Verdict {
        failures,
        inconclusive: scenarios.iter().copied().filter(|scenario| !observed.contains(scenario)).collect(),
    }
}

fn summary(verdict: &Verdict) -> String {
    let mut text = String::new();
    for scenario in &verdict.inconclusive {
        writeln!(text, "inconclusive: no incomplete idle index was sampled after the {scenario}").unwrap();
    }
    for failure in &verdict.failures {
        writeln!(text, "failure: {failure}").unwrap();
    }
    match (verdict.failures.len(), verdict.inconclusive.as_slice()) {
        (0, []) => text.push_str("verdict: pass"),
        (0, missing) => write!(text, "verdict: pass, inconclusive: {}", missing.join(", ")).unwrap(),
        (1, _) => text.push_str("verdict: fail (1 wrong answer)"),
        (count, _) => write!(text, "verdict: fail ({count} wrong answers)").unwrap(),
    }
    text
}

#[test]
fn a_late_parent_name_is_not_left_out() {
    let mut failures = Vec::new();
    for (stdout, expected) in [
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index"]}"#, Seen::Unknown),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete"},"notReadInTime":["index"]}"#, Seen::Unknown),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index.state"]}"#, Seen::Unknown),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["indexSync"]}"#, Seen::Unreadable),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["index.reindexRecommended"]}"#, Seen::Unreadable),
    ] {
        let raw = Raw { code: Some(0), stdout: stdout.into(), stderr: String::new() };
        let actual = seen(&raw);
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
        if !ready_fits(actual, &Err(NotReady::Incomplete("x".into()))) {
            failures.push(format!("{stdout}: {actual:?} did not fit an incomplete answer"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn inconclusive_scenarios_pass_and_wrong_answers_fail() {
    for (observed, failures, expected, text) in [
        (
            BTreeSet::new(),
            vec![],
            Verdict { failures: vec![], inconclusive: vec!["new folder", "base move"] },
            "inconclusive: no incomplete idle index was sampled after the new folder\ninconclusive: no incomplete idle index was sampled after the base move\nverdict: pass, inconclusive: new folder, base move",
        ),
        (
            BTreeSet::from(["new folder", "base move"]),
            vec![],
            Verdict { failures: vec![], inconclusive: vec![] },
            "verdict: pass",
        ),
        (
            BTreeSet::from(["base move"]),
            vec!["base move: ready answered Ok(())".to_owned()],
            Verdict {
                failures: vec!["base move: ready answered Ok(())".to_owned()],
                inconclusive: vec!["new folder"],
            },
            "inconclusive: no incomplete idle index was sampled after the new folder\nfailure: base move: ready answered Ok(())\nverdict: fail (1 wrong answer)",
        ),
    ] {
        let actual = verdict(failures, &observed, &["new folder", "base move"]);
        assert_eq!(actual, expected, "observed: {observed:?}");
        assert_eq!(summary(&actual), text, "observed: {observed:?}");
    }
}
