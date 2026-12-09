use std::collections::BTreeSet;
use std::fs;

use crate::build_id::this_build;
use receipts::{FailingTest, RunScope, Verdict};

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use super::staged_fixture_log::staged_fixture_log;

fn receipt_ids(repo: &Scratch) -> BTreeSet<String> {
    fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect()
}

fn platform_fixture(named: usize, rows: &[(usize, Verdict)]) -> (Scratch, Vec<String>, [String; 3]) {
    let repo = Scratch::repo();
    let current = receipts::current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let platforms = [current, other.to_string(), "freebsd-x86_64".to_string()];
    let check = if named == 0 {
        CHECK.to_string()
    } else {
        let listed = platforms[..named].iter().map(|platform| format!("\"{platform}\"")).collect::<Vec<_>>().join(", ");
        format!("{CHECK}platforms = [{listed}]\n")
    };
    repo.write("jin.toml", &check);
    repo.write("src/a.txt", "one\n");
    let initial = publish_receipt(&repo.0, &check, Verdict::Proven, &[]);
    let dir = repo.0.join("validation/jin/demo");
    let path = dir.join(format!("{initial}.json"));
    let mut receipt = receipts::read_receipt_file(&path).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(repo.0.join(".jin")).unwrap();
    let mut ids = Vec::new();
    for (index, (platform, verdict)) in rows.iter().enumerate() {
        receipt.platform = platforms[*platform].clone();
        receipt.time.started_ms = 1_700_000_000_000 + u64::try_from(index).unwrap();
        receipt.outcome.verdict = *verdict;
        if *verdict == Verdict::Failed {
            receipt.outcome.exit_code = Some(1);
            receipt.tests.passed = 0;
            receipt.tests.failed = 1;
            receipt.tests.failures = vec![FailingTest { name: "t_alpha".into(), place: String::new(), message: String::new() }];
        }
        let sealed = receipts::seal_receipt_built(receipt.clone(), this_build());
        ids.push(sealed.receipt.id.clone());
        if rows[..index].iter().any(|(earlier, _)| earlier == platform) {
            fs::write(dir.join(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();
        } else {
            let mut store = receipts::open_store(&repo.0).unwrap();
            let staged = staged_fixture_log(&store, b"log");
            store.publish_staged(
                &sealed, &["t_alpha".to_string()], RunScope::Whole, staged, &Default::default(),
            ).unwrap();
        }
    }
    repo.commit("platform receipts");
    (repo, ids, platforms)
}

macro_rules! platform_verb_cases {
    ($( $(#[$meta:meta])* $name:ident: $named:expr, $receipts:expr, $args:expr, $answer:expr, $platform:expr, $verdict:expr; )*) => {
        $(
            #[test]
            $(#[$meta])*
            fn $name() {
                let (repo, ids, platforms) = platform_fixture($named, $receipts);
                let before = receipt_ids(&repo);
                let args: &[&str] = $args;
                let (code, out, err) = repo.run(args);
                let id = &ids[$answer];
                let platform = &platforms[$platform];
                let verdict = $verdict;
                if verdict == "show_unmatched_owed" {
                    assert_eq!(code, 6, "{out} {err}");
                    assert!(out.contains(id), "{out}");
                    assert!(out.contains(&platforms[1]), "{out}");
                    assert_eq!(out.lines().last(), Some(format!("next: each platform the check names needs its own receipt: on {}, run: ccjin run demo", platforms[0]).as_str()), "{out}");
                    return;
                }
                if verdict == "show_disputed" {
                    assert_eq!(code, 5, "{out} {err}");
                    assert_eq!(out.lines().find(|line| line.starts_with("receipt  ")), Some(format!("receipt  {id}  in validation/jin/demo/").as_str()), "{out}");
                    let owed = format!("owed     {}", platforms[1]);
                    assert_eq!(out.lines().filter(|line| line.starts_with("owed ")).collect::<Vec<_>>(), vec![owed.as_str()], "{out}");
                    assert_eq!(out.lines().last(), Some("next: receipts disagree on this code: ccjin run demo --fresh settles it"), "{out}");
                    return;
                }
                if args.contains(&"--json") {
                    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
                    match verdict {
                        "unproven" => {
                            assert_eq!(code, 6, "{out} {err}");
                            assert_eq!(json["checks"][0]["owed"], serde_json::json!([platforms[1], platforms[2]]));
                            assert_eq!(json["next"], format!("each platform the check names needs its own receipt: on {} and {}, run: ccjin run demo", platforms[1], platforms[2]));
                        }
                        "failed_dispute" => {
                            assert_eq!(code, 1, "{out} {err}");
                            assert_eq!(json["checks"][0]["reason"], format!("t_alpha passed and failed on this code  receipts {} (proven, {}), {} (failed, {}) disagree on this code", ids[0], platforms[0], ids[1], platforms[0]));
                            assert_eq!(json["checks"][0]["disputed"], serde_json::json!(["t_alpha"]));
                            assert_eq!(json["checks"][0]["owed"], serde_json::json!([]));
                        }
                        "show_owed" => {
                            assert_eq!(code, 6, "{out} {err}");
                            assert_eq!(json["owed"], serde_json::json!([platforms[1], platforms[2]]));
                            assert_eq!(json["receipt"], ids[0]);
                            assert_eq!(json["platform"], platforms[0]);
                            assert_eq!(json["next"], format!("each platform the check names needs its own receipt: on {} and {}, run: ccjin run demo", platforms[1], platforms[2]));
                        }
                        _ => unreachable!(),
                    }
                    return;
                }
                let after = receipt_ids(&repo);
                let new_ids: Vec<_> = after.difference(&before).collect();
                if args[0] == "run" {
                    assert!(before.is_subset(&after), "a run removed receipt ids");
                    assert_eq!(new_ids.len(), usize::from(matches!(verdict, "ran" | "ran_unproven")), "unexpected new receipt ids");
                }
                let expected = match (args[0], verdict) {
                    ("show", _) => format!("platform {platform}  machine zit"),
                    (_, "unproven" | "ran_unproven") => format!("demo  command  unproven  no proof from {}: each platform the check names needs its own receipt", platforms.iter().take($named).skip($platform).cloned().collect::<Vec<_>>().join(", ")),
                    ("run", "ran") => {
                        let path = repo.0.join("validation/jin/demo").join(format!("{}.json", new_ids[0]));
                        let receipt = receipts::read_receipt_file(&path).unwrap();
                        let receipts::TimeAnswer::Measured(wall) = receipts::receipt_times(&receipt).wall else {
                            panic!("the run's wall time was not measured: {:?}", receipts::receipt_times(&receipt).wall);
                        };
                        format!("demo  command  proven  not counted  ran {} s", wall.round())
                    },
                    ("run", "failed_dispute") => format!("demo  command  failed  1 test, 1 failed  t_alpha passed and failed on this code  receipts {} (proven, {}), {} (failed, {}) disagree on this code  receipt {id}, {platform}; nothing it covers has changed; not run again", ids[0], platforms[0], ids[1], platforms[0]),
                    (_, "failed_dispute") => format!("demo  command  failed  on this code  receipt {id}  ({platform})  t_alpha passed and failed on this code  receipts {} (proven, {}), {} (failed, {}) disagree on this code", ids[0], platforms[0], ids[1], platforms[0]),
                    ("run", "failed") => format!("demo  command  failed  1 test, 1 failed  receipt {id}, {platform}; nothing it covers has changed; not run again"),
                    ("run", _) => format!("demo  command  proven  1 test  receipt {id}, {platform}; nothing it covers has changed; not run again"),
                    _ => format!("demo  command  {verdict}  on this code  receipt {id}  ({platform})"),
                };
                let line = out.lines().find(|line| if args[0] == "show" { line.starts_with("platform ") } else { line.starts_with("demo  ") });
                assert_eq!(line, Some(expected.as_str()), "{out} {err}");
                assert_eq!(code, match verdict { "failed" | "failed_dispute" => 1, "unproven" | "ran_unproven" | "show_owed" => 6, _ => 0 }, "{out} {err}");
                if matches!(verdict, "unproven" | "ran_unproven") {
                    let owed: Vec<_> = platforms.iter().take($named).skip($platform).cloned().collect();
                    let places = if owed.len() == 1 { owed[0].clone() } else { format!("{} and {}", owed[0], owed[1]) };
                    assert_eq!(out.lines().last(), Some(format!("next: each platform the check names needs its own receipt: on {places}, run: ccjin run demo").as_str()), "{out}");
                }
                if args[0] == "show" {
                    assert_eq!(out.lines().find(|line| line.starts_with("receipt  ")), Some(format!("receipt  {id}  in validation/jin/demo/").as_str()), "{out}");
                    assert_eq!(out.lines().find(|line| line.starts_with("verdict  ")), Some(if verdict == "failed" { "verdict  failed  exit code 1" } else { "verdict  proven  exit code 0" }), "{out}");
                    if verdict == "show_owed" {
                        let owed = format!("owed     {}, {}", platforms[1], platforms[2]);
                        assert_eq!(out.lines().filter(|line| line.starts_with("owed ")).collect::<Vec<_>>(), vec![owed.as_str()], "{out}");
                        assert!(out.find("tests    ").unwrap() < out.find(&owed).unwrap(), "{out}");
                        assert!(out.find(&owed).unwrap() < out.find("next:").unwrap(), "{out}");
                        assert_eq!(out.lines().last(), Some(format!("next: each platform the check names needs its own receipt: on {} and {}, run: ccjin run demo", platforms[1], platforms[2]).as_str()), "{out}");
                    }
                }
            }
        )*
    };
}

#[test]
fn platform_verb_owed_show_by_id() {
    let (repo, ids, _) = platform_fixture(3, OWED);
    let (code, out, err) = repo.run(&["show", &ids[0]]);
    assert_eq!(code, 0, "{out} {err}");
    assert_eq!(out.lines().last(), Some(format!("next: the whole output: ccjin show {} --log", ids[0]).as_str()), "{out}");
}

#[test]
fn platform_verb_other_only_show_names_other_platform() {
    let (repo, _, platforms) = platform_fixture(0, OTHER_ONLY);
    let (code, out, err) = repo.run(&["show", "demo"]);
    assert_eq!(code, 0, "{out} {err}");
    assert!(format!("{out}{err}").contains(&platforms[1]), "{out} {err}");
}

#[test]
fn platform_verb_status_shows_each_other_named_platform() {
    let (repo, ids, platforms) = platform_fixture(2, B);
    let (code, out, err) = repo.run(&["status"]);
    assert_eq!(code, 0, "{out} {err}");
    let others: Vec<&str> = out.lines().filter(|line| line.starts_with("  other ")).collect();
    assert_eq!(others, vec![format!("  other    {}  proven  receipt {}", platforms[1], ids[1]).as_str()], "{out}");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "{out} {err}");
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(json["checks"][0]["others"], serde_json::json!([{ "platform": platforms[1], "verdict": "proven", "receipt": ids[1] }]), "{out}");
}

#[test]
fn platform_verb_other_failed_run_names_the_runs_own_file() {
    let (repo, ids, platforms) = platform_fixture(2, OTHER_FAILED);
    let before = receipt_ids(&repo);
    let (code, out, err) = repo.run(&["run", "--json"]);
    assert_eq!(code, 1, "{out} {err}");
    let after = receipt_ids(&repo);
    let new_ids: Vec<_> = after.difference(&before).collect();
    assert_eq!(new_ids.len(), 1, "this machine's part runs: {out} {err}");
    let json: serde_json::Value = serde_json::from_str(&out).unwrap();
    let check = &json["checks"][0];
    assert_eq!(check["verdict"], "failed", "{out}");
    assert_eq!(check["receipt"], ids[0], "{out}");
    assert_eq!(check["platform"], platforms[1], "{out}");
    assert_eq!(check["answered"], true, "{out}");
    assert!(check["ran_seconds"].as_u64().is_some(), "{out}");
    assert_eq!(check["ran_duration"], "measured", "{out}");
    assert_eq!(check["receipt_file"], format!("validation/jin/demo/{}.json", new_ids[0]), "{out}");
}

#[test]
fn platform_verb_other_failed_run_text_distinguishes_deciding_receipt_from_local_run() {
    let (repo, ids, platforms) = platform_fixture(2, OTHER_FAILED);
    let before = receipt_ids(&repo);
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 1, "{out} {err}");
    let after = receipt_ids(&repo);
    let new_ids: Vec<_> = after.difference(&before).collect();
    assert_eq!(new_ids.len(), 1, "this machine's part runs: {out} {err}");
    assert!(out.lines().any(|line| line == format!("  receipt: validation/jin/demo/{}.json", new_ids[0])), "{out}");
    let line = out.lines().find(|line| line.starts_with("demo  ")).unwrap();
    assert_eq!(line.split("  ").nth(2), Some("failed"), "{line}");
    assert!(!line.contains("not run again"), "{line}");
    assert!(!line.contains("nothing it covers has changed"), "{line}");
    let prefix = format!("receipt {}, {} decides; ran here ", ids[0], platforms[1]);
    let seconds = line.split_once(&prefix).and_then(|(_, rest)| rest.strip_suffix(" s"));
    assert!(seconds.is_some_and(|seconds| seconds.parse::<u64>().is_ok()), "{line}");
}

const A: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Failed)];
const B: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Proven), (2, Verdict::Failed)];
const C: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Proven), (2, Verdict::Proven), (2, Verdict::Failed)];
const E: &[(usize, Verdict)] = &[(0, Verdict::Proven), (2, Verdict::Failed)];
const OWED: &[(usize, Verdict)] = &[(0, Verdict::Proven)];
const OTHER_ONLY: &[(usize, Verdict)] = &[(1, Verdict::Proven)];
const OTHER_FAILED: &[(usize, Verdict)] = &[(1, Verdict::Failed)];
const FAILED_DISPUTE: &[(usize, Verdict)] = &[(0, Verdict::Proven), (0, Verdict::Failed), (1, Verdict::Failed)];
const LOCAL_DISPUTE: &[(usize, Verdict)] = &[(0, Verdict::Failed), (0, Verdict::Proven)];

platform_verb_cases! {
    platform_verb_a_run: 2, A, &["run"], 1, 1, "failed";
    platform_verb_a_status: 2, A, &["status"], 1, 1, "failed";
    platform_verb_a_proven: 2, A, &["proven", "HEAD"], 1, 1, "failed";
    platform_verb_a_show: 2, A, &["show", "demo"], 1, 1, "failed";
    platform_verb_b_run: 2, B, &["run"], 0, 0, "proven";
    platform_verb_b_run_here: 2, B, &["run", "--here"], 0, 0, "proven";
    platform_verb_other_anywhere_run: 0, OTHER_ONLY, &["run", "--anywhere"], 0, 1, "proven";
    platform_verb_other_anywhere_show: 0, OTHER_ONLY, &["show", "demo", "--anywhere"], 0, 1, "proven";
    platform_verb_b_status: 2, B, &["status"], 0, 0, "proven";
    platform_verb_b_proven: 2, B, &["proven", "HEAD"], 1, 1, "proven";
    // Another platform's newer pass must not replace this platform's answer.
    platform_verb_b_show: 2, B, &["show", "demo"], 0, 0, "proven";
    platform_verb_c_run: 2, C, &["run"], 0, 0, "proven";
    platform_verb_c_status: 2, C, &["status"], 0, 0, "proven";
    platform_verb_c_proven: 2, C, &["proven", "HEAD"], 1, 1, "proven";
    // Without named platforms run and status look at this machine's platform alone; proven reads every platform.
    platform_verb_d_run: 0, A, &["run"], 0, 0, "proven";
    platform_verb_d_status: 0, A, &["status"], 0, 0, "proven";
    platform_verb_d_proven: 0, A, &["proven", "HEAD"], 1, 1, "failed";
    // This platform's pass answers only with every named platform proven; otherwise the owed platforms are named
    // and nothing runs. A failure on an unnamed platform does not count.
    platform_verb_e_run: 2, E, &["run"], 0, 1, "unproven";
    platform_verb_e_status: 2, E, &["status"], 0, 1, "unproven";
    platform_verb_owed_run: 3, OWED, &["run"], 0, 1, "unproven";
    platform_verb_owed_run_json: 3, OWED, &["run", "--json"], 0, 1, "unproven";
    platform_verb_owed_status: 3, OWED, &["status"], 0, 1, "unproven";
    platform_verb_owed_show: 3, OWED, &["show", "demo"], 0, 0, "show_owed";
    platform_verb_owed_show_json: 3, OWED, &["show", "demo", "--json"], 0, 0, "show_owed";
    platform_verb_other_only_run: 2, OTHER_ONLY, &["run"], 0, 0, "ran";
    platform_verb_other_only_show: 2, OTHER_ONLY, &["show", "demo"], 0, 1, "show_unmatched_owed";
    platform_verb_dispute_show: 2, LOCAL_DISPUTE, &["show", "demo"], 1, 0, "show_disputed";
    platform_verb_ran_owed_run: 3, OTHER_ONLY, &["run"], 0, 2, "ran_unproven";
    platform_verb_failed_dispute_run: 2, FAILED_DISPUTE, &["run"], 2, 1, "failed_dispute";
    platform_verb_failed_dispute_status: 2, FAILED_DISPUTE, &["status"], 2, 1, "failed_dispute";
    platform_verb_failed_dispute_status_json: 2, FAILED_DISPUTE, &["status", "--json"], 2, 1, "failed_dispute";
    platform_verb_failed_dispute_proven: 2, FAILED_DISPUTE, &["proven", "HEAD"], 2, 1, "failed_dispute";
}
