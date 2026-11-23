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

fn platform_fixture(named: bool, rows: &[(usize, Verdict)]) -> (Scratch, Vec<String>, [String; 3]) {
    let repo = Scratch::repo();
    let current = receipts::current_platform();
    let other = if current == "linux-x86_64" { "macos-arm64" } else { "linux-x86_64" };
    let platforms = [current, other.to_string(), "freebsd-x86_64".to_string()];
    let check = if named {
        format!("{CHECK}platforms = [\"{}\", \"{}\"]\n", platforms[0], platforms[1])
    } else {
        CHECK.to_string()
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
                let expected = match (args[0], verdict) {
                    ("show", _) => format!("platform {platform}  machine zit"),
                    ("status", "unproven") => format!("demo  command  unproven  no proof from {platform}: each platform the check names needs its own receipt"),
                    ("run", "failed") => format!("demo  command  failed  1 test, 1 failed  receipt {id}, {platform}; nothing it covers has changed; not run again"),
                    ("run", _) => format!("demo  command  proven  1 test  receipt {id}, {platform}; nothing it covers has changed; not run again"),
                    _ => format!("demo  command  {verdict}  on this code  receipt {id}  ({platform})"),
                };
                let line = out.lines().find(|line| if args[0] == "show" { line.starts_with("platform ") } else { line.starts_with("demo  ") });
                assert_eq!(line, Some(expected.as_str()), "{out} {err}");
                assert_eq!(code, match verdict { "failed" => 1, "unproven" => 6, _ => 0 }, "{out} {err}");
                if args[0] == "show" {
                    assert_eq!(out.lines().find(|line| line.starts_with("receipt  ")), Some(format!("receipt  {id}  in validation/tensile/demo/").as_str()), "{out}");
                    assert_eq!(out.lines().find(|line| line.starts_with("verdict  ")), Some(if verdict == "failed" { "verdict  failed  exit code 1" } else { "verdict  proven  exit code 0" }), "{out}");
                }
                if args[0] == "run" {
                    assert_eq!(receipt_ids(&repo), before, "an answered run changed receipt ids");
                }
            }
        )*
    };
}

const A: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Failed)];
const B: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Proven), (2, Verdict::Failed)];
const C: &[(usize, Verdict)] = &[(0, Verdict::Proven), (1, Verdict::Proven), (2, Verdict::Proven), (2, Verdict::Failed)];
const E: &[(usize, Verdict)] = &[(0, Verdict::Proven), (2, Verdict::Failed)];

platform_verb_cases! {
    platform_verb_a_run: true, A, &["run"], 1, 1, "failed";
    platform_verb_a_status: true, A, &["status"], 1, 1, "failed";
    platform_verb_a_proven: true, A, &["proven", "HEAD"], 1, 1, "failed";
    platform_verb_a_show: true, A, &["show", "demo"], 1, 1, "failed";
    platform_verb_b_run: true, B, &["run"], 1, 1, "proven";
    platform_verb_b_status: true, B, &["status"], 1, 1, "proven";
    platform_verb_b_proven: true, B, &["proven", "HEAD"], 1, 1, "proven";
    platform_verb_b_show: true, B, &["show", "demo"], 1, 1, "proven";
    platform_verb_c_run: true, C, &["run"], 1, 1, "proven";
    platform_verb_c_status: true, C, &["status"], 1, 1, "proven";
    platform_verb_c_proven: true, C, &["proven", "HEAD"], 1, 1, "proven";
    platform_verb_d_run: false, A, &["run"], 1, 1, "failed";
    platform_verb_d_status: false, A, &["status"], 1, 1, "failed";
    platform_verb_d_proven: false, A, &["proven", "HEAD"], 1, 1, "failed";
    // A platform the check does not name does not count, so its failed receipt is ignored: the one counted pass
    // answers run, while status is unproven for want of a proof from the other named platform (designer question 2).
    platform_verb_e_run: true, E, &["run"], 0, 0, "proven";
    platform_verb_e_status: true, E, &["status"], 0, 1, "unproven";
}
