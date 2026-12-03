use std::collections::BTreeMap;
use std::path::Path;

use tempfile::tempdir;

use super::{fixture_receipt, proof_at_commit_with, NarrowedProof};
use crate::test_repo::{git, repo_with, write};
use crate::receipt::{seal_receipt_built, Receipt, Verdict};
use crate::{check_key, CoverEntry, EntryContent, Here, Narrowing};

fn setup(repo: &Path, rules: &str) -> crate::ReceiptKey {
    let text = format!("[[check]]\nid = \"app\"\nrun = \"cargo test\"\ncovers = [\"src\"]\n{rules}");
    repo_with(repo, &[("jin.toml", &text), ("src/main.txt", "app\n")]);
    let files = [checks::CheckFile { path: "jin.toml".into(), text }];
    let read = checks::read_checks(&files, &|_| true);
    assert!(read.problems.is_empty(), "{:?}", read.problems);
    let covered = [CoverEntry {
        path: "src/main.txt".into(),
        content: EntryContent::File { executable: false, bytes: b"app\n".to_vec() },
    }];
    check_key(&covered, &read.checks[0], &files).unwrap()
}

fn commit_receipt(repo: &Path, receipt: Receipt) -> String {
    let sealed = seal_receipt_built(receipt, "fixture-build");
    write(repo, &format!("validation/jin/app/{}.json", sealed.receipt.id), &sealed.text);
    git(repo, &["add", "--all"]);
    git(repo, &["commit", "-m", "receipt"]);
    sealed.receipt.id
}

#[test]
fn platforms_require_a_proven_receipt_on_each_platform() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let key = setup(repo, "platforms = [\"linux-x86_64\", \"macos-arm64\"]\n");
    let mut linux = fixture_receipt("app", &key.code, "linux-x86_64", 1_000, Verdict::Proven);
    linux.check.definition_hash = key.definition.clone();
    commit_receipt(repo, linux);
    let narrowing = Narrowing { now_ms: 61_000, ..Default::default() };

    let result: NarrowedProof = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
    assert_eq!(result.proof.checks.len(), 1);
    assert_eq!(result.standings.len(), 1);
    assert_eq!(result.proof.checks[0].receipt, None);
    assert_eq!(result.standings[0].missing_platforms, ["macos-arm64"]);
    assert_eq!(result.standings[0].answer, None);

    let mut macos = fixture_receipt("app", &key.code, "macos-arm64", 2_000, Verdict::Proven);
    macos.check.definition_hash = key.definition.clone();
    let macos_id = commit_receipt(repo, macos);
    let result = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
    assert_eq!(result.proof.checks.len(), 1);
    assert_eq!(result.standings.len(), 1);
    assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()), Some(macos_id.as_str()));
    assert!(result.standings[0].missing_platforms.is_empty());
    assert_eq!(result.standings[0].answer.as_ref().map(|a| a.receipt.id.as_str()), Some(macos_id.as_str()));
}

#[test]
fn here_requires_matching_platform_and_recorded_tools() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let key = setup(repo, "");
    let mut receipt = fixture_receipt("app", &key.code, "linux-x86_64", 1_000, Verdict::Proven);
    receipt.check.definition_hash = key.definition;
    receipt.tools = BTreeMap::from([("cargo".into(), "1.80".into())]);
    let id = commit_receipt(repo, receipt);

    for (platform, version, matches) in [
        (Some("macos-arm64"), "1.80", false),
        (Some("linux-x86_64"), "1.79", false),
        (Some("linux-x86_64"), "1.80", true),
        (None, "1.80", true),
    ] {
        let here = platform.map(|platform| Here {
            platform: platform.into(),
            tools: BTreeMap::from([("cargo".into(), version.into())]),
        });
        let narrowing = Narrowing { here, now_ms: 61_000, ..Default::default() };
        let result = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
        assert_eq!(result.proof.checks.len(), 1);
        assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()),
            if matches { Some(id.as_str()) } else { None }, "{platform:?} {version}");
    }
}

#[test]
fn fresh_receipt_counts_only_with_sufficient_max_age() {
    let dir = tempdir().unwrap();
    let repo = dir.path();
    let key = setup(repo, "fresh = true\n");
    let mut receipt = fixture_receipt("app", &key.code, "linux-x86_64", 1_000, Verdict::Proven);
    receipt.check.definition_hash = key.definition;
    let id = commit_receipt(repo, receipt);

    for (max_age_ms, counts) in [(None, false), (Some(60_000), true), (Some(59_999), false)] {
        let narrowing = Narrowing { max_age_ms, now_ms: 61_000, ..Default::default() };
        let result = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
        assert_eq!(result.proof.checks.len(), 1);
        assert_eq!(result.standings.len(), 1);
        assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| r.id.as_str()),
            if counts { Some(id.as_str()) } else { None }, "max age {max_age_ms:?}");
        assert_eq!(result.standings[0].receipt.as_ref().map(|a| a.receipt.id.as_str()), Some(id.as_str()));
        assert_eq!(result.standings[0].age_ms, Some(60_000));
        assert_eq!(result.standings[0].counts, counts, "max age {max_age_ms:?}");
    }
}

#[test]
fn flaky_receipt_answers_and_counts_under_the_requested_rules() {
    let rows = [
        ("one platform, flaky does not count", "", false, false, false),
        ("one platform, caller accepts flaky", "", true, false, true),
        ("one platform, check accepts flaky", "flaky_ok = true\n", false, false, true),
        ("two platforms, flaky does not count", "platforms = [\"linux-x86_64\", \"macos-arm64\"]\n", false, true, false),
        ("two platforms, caller accepts flaky", "platforms = [\"linux-x86_64\", \"macos-arm64\"]\n", true, true, true),
    ];
    for (name, rules, flaky_ok, two_platforms, counts) in rows {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        let key = setup(repo, rules);
        if two_platforms {
            let mut linux = fixture_receipt("app", &key.code, "linux-x86_64", 1_000, Verdict::Proven);
            linux.check.definition_hash = key.definition.clone();
            commit_receipt(repo, linux);
        }
        let platform = if two_platforms { "macos-arm64" } else { "linux-x86_64" };
        let mut flaky = fixture_receipt("app", &key.code, platform, 2_000, Verdict::Flaky);
        flaky.check.definition_hash = key.definition;
        let id = commit_receipt(repo, flaky);
        let narrowing = Narrowing { flaky_ok, ..Default::default() };

        let result = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
        assert_eq!(result.standings[0].counts, counts, "{name}");
        assert_eq!(result.standings[0].answer.as_ref().map(|a| &a.receipt.id), Some(&id), "{name}");
        assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| &r.id), Some(&id), "{name}");
        assert!(result.standings[0].missing_platforms.is_empty(), "{name}");
    }
}

#[test]
fn here_takes_another_named_platform_failure_as_the_check_receipt() {
    // Each row: name, macos's verdict, whether the proof's receipt is macos's (else linux's, this machine's).
    let rows = [("macos newer failed", Verdict::Failed, true), ("macos newer proven", Verdict::Proven, false)];
    for (name, macos_verdict, macos_stands) in rows {
        let dir = tempdir().unwrap();
        let repo = dir.path();
        let key = setup(repo, "platforms = [\"linux-x86_64\", \"macos-arm64\"]\n");
        let made = |platform: &str, started_ms: u64, verdict: Verdict| {
            let mut receipt = fixture_receipt("app", &key.code, platform, started_ms, verdict);
            receipt.check.definition_hash = key.definition.clone();
            receipt.tools = BTreeMap::from([("cargo".into(), "1.80".into())]);
            receipt
        };
        let linux_id = commit_receipt(repo, made("linux-x86_64", 1_000, Verdict::Proven));
        let macos_id = commit_receipt(repo, made("macos-arm64", 2_000, macos_verdict));
        let here = Here { platform: "linux-x86_64".into(), tools: BTreeMap::from([("cargo".into(), "1.80".into())]) };
        let narrowing = Narrowing { here: Some(here), now_ms: 61_000, ..Default::default() };

        let result = proof_at_commit_with(repo, "HEAD", &|_| vec![], &narrowing).unwrap();
        let expected = if macos_stands { &macos_id } else { &linux_id };
        assert_eq!(result.proof.checks[0].receipt.as_ref().map(|r| &r.id), Some(expected), "{name}");
        assert_eq!(result.standings[0].answer.as_ref().map(|a| &a.receipt.id), Some(&linux_id), "{name}");
    }
}
