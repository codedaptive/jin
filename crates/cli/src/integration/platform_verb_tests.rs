use std::collections::BTreeSet;
use std::fs;

use receipts::{FailingTest, RunScope, Verdict};

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};

fn receipt_ids(repo: &Scratch) -> BTreeSet<String> {
    fs::read_dir(repo.0.join("validation/tensile/demo")).unwrap()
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
    repo.write("tensile.toml", &check);
    repo.write("src/a.txt", "one\n");
    let initial = publish_receipt(&repo.0, &check, Verdict::Proven, &[]);
    let dir = repo.0.join("validation/tensile/demo");
    let path = dir.join(format!("{initial}.json"));
    let mut receipt = receipts::read_receipt_file(&path).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir_all(repo.0.join(".tensile")).unwrap();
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
        let sealed = receipts::seal_receipt(receipt.clone());
        ids.push(sealed.receipt.id.clone());
        if rows[..index].iter().any(|(earlier, _)| earlier == platform) {
            fs::write(dir.join(format!("{}.json", sealed.receipt.id)), sealed.text).unwrap();
        } else {
            receipts::open_store(&repo.0).unwrap().publish(
                &sealed, &["t_alpha".to_string()], RunScope::Whole, b"log", &Default::default(),
            ).unwrap();
        }
    }
    repo.commit("platform receipts");
    (repo, ids, platforms)
}

macro_rules! platform_verb_cases {
    ($( $name:ident: $named:expr, $receipts:expr, $args:expr, $answer:expr, $platform:expr, $verdict:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let (repo, ids, platforms) = platform_fixture($named, $receipts);
                let before = receipt_ids(&repo);
                let args: &[&str] = $args;
                let (code, out, err) = repo.run(args);
                let id = &ids[$answer];
                let platform = &platforms[$platform];
                let verdict = $verdict;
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
                        let path = repo.0.join("validation/tensile/demo").join(format!("{}.json", new_ids[0]));
                        let receipt = receipts::read_receipt_file(&path).unwrap();
                        format!("demo  command  proven  0 tests  ran {} s", receipt.time.wall_seconds.round())
                    },
                    ("run", "failed_dispute") => format!("demo  command  failed  1 test, 1 failed  receipts {} (proven, {}), {} (failed, {}) disagree on this code  receipt {id}, {platform}; nothing it covers has changed; not run again", ids[0], platforms[0], ids[1], platforms[0]),
                    (_, "failed_dispute") => format!("demo  command  failed  on this code  receipt {id}  ({platform})  receipts {} (proven, {}), {} (failed, {}) disagree on this code", ids[0], platforms[0], ids[1], platforms[0]),
                    ("run", "failed") => format!("demo  command  failed  1 test, 1 failed  receipt {id}, {platform}; nothing it covers has changed; not run again"),
                    ("run", _) => format!("demo  command  proven  1 test  receipt {id}, {platform}; nothing it covers has changed; not run again"),
                    _ => format!("demo  command  {verdict}  on this code  receipt {id}  ({platform})"),
                };
                let line = out.lines().find(|line| if args[0] == "show" { line.starts_with("platform ") } else { line.starts_with("demo  ") });
                assert_eq!(line, Some(expected.as_str()), "{out} {err}");
                assert_eq!(code, match verdict { "failed" | "failed_dispute" => 1, "unproven" | "ran_unproven" => 6, _ => 0 }, "{out} {err}");
                if args[0] == "show" {
                    assert_eq!(out.lines().find(|line| line.starts_with("receipt  ")), Some(format!("receipt  {id}  in validation/tensile/demo/").as_str()), "{out}");
                    assert_eq!(out.lines().find(|line| line.starts_with("verdict  ")), Some(if verdict == "failed" { "verdict  failed  exit code 1" } else { "verdict  proven  exit code 0" }), "{out}");
                }
            }
        )*
    };
}

const A: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Failed)];
const B: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Proven), (2, Verdict::Failed)];
const C: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Proven), (2, Verdict::Proven), (2, Verdict::Failed)];
const E: &[(usize, Verdict)] = &[(0, Verdict::Proven), (2, Verdict::Failed)];
const OWED: &[(usize, Verdict)] = &[(0, Verdict::Proven)];
const OTHER_ONLY: &[(usize, Verdict)] = &[(1, Verdict::Proven)];
const FAILED_DISPUTE: &[(usize, Verdict)] = &[(0, Verdict::Proven), (0, Verdict::Failed), (1, Verdict::Failed)];

platform_verb_cases! {
    platform_verb_a_run: 2, A, &["run"], 1, 1, "failed";
    platform_verb_a_status: 2, A, &["status"], 1, 1, "failed";
    platform_verb_a_proven: 2, A, &["proven", "HEAD"], 1, 1, "failed";
    platform_verb_a_show: 2, A, &["show", "demo"], 1, 1, "failed";
    platform_verb_b_run: 2, B, &["run"], 0, 0, "proven";
    platform_verb_b_status: 2, B, &["status"], 1, 1, "proven";
    platform_verb_b_proven: 2, B, &["proven", "HEAD"], 1, 1, "proven";
    platform_verb_b_show: 2, B, &["show", "demo"], 1, 1, "proven";
    platform_verb_c_run: 2, C, &["run"], 0, 0, "proven";
    platform_verb_c_status: 2, C, &["status"], 1, 1, "proven";
    platform_verb_c_proven: 2, C, &["proven", "HEAD"], 1, 1, "proven";
    platform_verb_d_run: 0, A, &["run"], 1, 1, "failed";
    platform_verb_d_status: 0, A, &["status"], 1, 1, "failed";
    platform_verb_d_proven: 0, A, &["proven", "HEAD"], 1, 1, "failed";
    // This platform's pass answers only with every named platform proven; otherwise the owed platforms are named
    // and nothing runs. A failure on an unnamed platform does not count.
    platform_verb_e_run: 2, E, &["run"], 0, 1, "unproven";
    platform_verb_e_status: 2, E, &["status"], 0, 1, "unproven";
    platform_verb_owed_run: 3, OWED, &["run"], 0, 1, "unproven";
    platform_verb_owed_status: 3, OWED, &["status"], 0, 1, "unproven";
    platform_verb_other_only_run: 2, OTHER_ONLY, &["run"], 0, 0, "ran";
    platform_verb_ran_owed_run: 3, OTHER_ONLY, &["run"], 0, 2, "ran_unproven";
    platform_verb_failed_dispute_run: 2, FAILED_DISPUTE, &["run"], 2, 1, "failed_dispute";
    platform_verb_failed_dispute_status: 2, FAILED_DISPUTE, &["status"], 2, 1, "failed_dispute";
    platform_verb_failed_dispute_proven: 2, FAILED_DISPUTE, &["proven", "HEAD"], 2, 1, "failed_dispute";
}
