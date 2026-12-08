use std::cell::Cell;
use std::collections::BTreeMap;

use checks::{Check, CheckFile, CheckIndex, Cover, Kind};
use receipts::{
    check_definition_hash_with_index, code_hash, file_digests, CheckPart, CodePart, CoverEntry, CoverRules, EntryContent, Here,
    LogPart, Narrowing, Outcome, Receipt, RunScope, StoredReceipt, TestsPart, TimePart,
};
use runners::CoveredCode;

use super::{check_status, StatusReads};
use crate::report::{CheckReport, OtherReceipt, TestCounts, Verdict};
use receipts::Verdict as R;

fn check() -> Check {
    Check::new("unit".into(), "jin.toml".into(), vec!["make".into(), "test".into()], Kind::Test, Cover::Paths(vec!["src".into()]))
}

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

/// The build that signs every receipt `stored` makes.
const BUILD: &str = "test-build";

/// A receipt made on `code` (the entries it covered) for the definition hash `definition`, signed by `BUILD` over
/// `id`, with no reach.
#[allow(clippy::needless_update)]
fn stored(id: &str, started_ms: u64, verdict: receipts::Verdict, code: &[CoverEntry], definition: &str) -> Receipt {
    let rules = CoverRules::default();
    Receipt {
        id: id.into(),
        check: CheckPart {
            id: "unit".into(),
            kind: "test".into(),
            level: None,
            definition: Default::default(),
            definition_hash: definition.into(),
        },
        code: CodePart {
            before: code_hash(code, &rules),
            after: code_hash(code, &rules),
            cover: "declared".into(),
            paths: vec!["src".into()],
            files: file_digests(code, &rules),
            commit: None,
            clean: None,
            sealed: false,
            ..Default::default()
        },
        platform: "macos-aarch64".into(),
        tools: BTreeMap::new(),
        machine: "m1".into(),
        outcome: Outcome { verdict, reason: String::new(), exit_code: Some(0) },
        tests: TestsPart {
            passed: 3,
            failed: 0,
            skipped: 0,
            failures: Vec::new(),
            list: "aa".into(),
            earlier_list: None,
            missing: Vec::new(),
        },
        selection: "all".into(),
        time: TimePart { started_ms, wall_seconds: 1.0, cpu_seconds: 1.0, build_seconds: None, load: None },
        log: LogPart { chars: 0, hash: "00".into() },
        build: Some(BUILD.into()),
        signature: Some(receipts::sign(id, BUILD)),
        ..Default::default()
    }
}

/// A case: its name, the check, the check files it was read from, its covered-code hash with the package paths it was
/// taken over or why it could not be read, the covered code whose entries `StatusReads::entries` gives, how many times
/// check_status calls it, its receipts, the narrowing asked under, the answer.
type Row<'a> = (
    &'a str,
    Check,
    &'a [CheckFile],
    Result<(&'a str, &'a [String]), &'a str>,
    Result<&'a CoveredCode, &'a str>,
    usize,
    Vec<StoredReceipt>,
    Narrowing,
    CheckReport,
);

/// Nothing narrowed, asked 45 s after a receipt that starts at 100 ms.
#[allow(clippy::needless_update)]
fn plain() -> Narrowing {
    Narrowing { here: None, max_age_ms: None, now_ms: 45_100, ..Default::default() }
}

fn whole(receipt: Receipt, in_directory: bool) -> StoredReceipt {
    StoredReceipt { receipt, scope: RunScope::Whole, in_directory }
}

fn base() -> CheckReport {
    CheckReport { id: "unit".into(), kind: "test".into(), ..CheckReport::default() }
}

#[test]
fn check_status_answers_only_from_a_shared_receipt_of_the_key() {
    // What the check covers now: `src/a.rs`. The folder also holds `README.md`, which it does not cover.
    let now = [file("src/a.rs", b"one")];
    let folder = vec![file("README.md", b"readme"), file("src/a.rs", b"one")];
    let covered = CoveredCode { entries: folder.clone(), hash: code_hash(&now, &CoverRules::default()) };
    // A hash taken over the whole folder, not over what cover_refs_with says the check covers.
    let disagrees = CoveredCode { entries: folder.clone(), hash: code_hash(&folder, &CoverRules::default()) };
    let unreadable = "could not list the folder's files: git is not installed";
    let before = [file("src/a.rs", b"old"), file("src/gone.rs", b"gone")];
    let def = check_definition_hash_with_index(&check(), &CheckIndex::new(&[]));
    let other_def = "ff".repeat(32);
    let proven_now = stored("1111111111111111", 100, receipts::Verdict::Proven, &now, &def);
    let unproven = |reason: Option<&str>| CheckReport { reason: reason.map(String::from), ..base() };
    // A package check on two packages: its hash, as the runners crate takes it, is over `app`'s own files only.
    let package = Check { cover: Cover::Package(Some("app".into())), runner: Some("cargo".into()), ..check() };
    let app_toml = file("crates/app/Cargo.toml", b"[package]\nname = \"app\"\n");
    let app_now = [app_toml.clone(), file("crates/app/src/lib.rs", b"new")];
    let app_before = [app_toml, file("crates/app/src/lib.rs", b"old")];
    let mut two_packages = app_now.to_vec();
    two_packages.push(file("crates/other/Cargo.toml", b"[package]\nname = \"other\"\n"));
    two_packages.push(file("crates/other/src/lib.rs", b"other"));
    let package_covered = CoveredCode { entries: two_packages, hash: code_hash(&app_now, &CoverRules::default()) };
    // The package paths that hash was taken over, as the runners crate resolves `app`.
    let app_package = ["crates/app".to_string()];
    let package_def = check_definition_hash_with_index(&package, &CheckIndex::new(&[]));
    let two_platforms = Check { platforms: vec!["macos-aarch64".into(), "linux-x86_64".into()], ..check() };
    let two_platforms_def = check_definition_hash_with_index(&two_platforms, &CheckIndex::new(&[]));
    let made_here = Narrowing {
        here: Some(Here { platform: "macos-aarch64".into(), tools: BTreeMap::new() }),
        ..plain()
    };
    // A measure with numbers, read from real check file text: its key's definition hash carries the numbers. A
    // measure is fresh, so its receipt counts only under --max-age.
    let measure_text = "[[check]]\nid = \"unit\"\nrun = \"bench.sh\"\nkind = \"measure\"\n\
                        numbers = { p50_ms = { max = 40 } }\n";
    let measure_files = [CheckFile { path: "jin.toml".into(), text: measure_text.into() }];
    let measure = checks::read_checks(&measure_files, &|_| true).checks.remove(0);
    let measure_def = check_definition_hash_with_index(&measure, &CheckIndex::new(&measure_files));
    // The hash with no numbers: SHA-256 of the measure's definition alone.
    let measure_plain_def = receipts::sha256_hex(&checks::definition_with_numbers(&measure, &[]));
    let foreign_proven =
        Receipt { platform: "linux-x86_64".into(), ..stored("9999999999999999", 200, R::Proven, &now, &def) };
    // A disputed pair on one platform, whose tests the reads name none of.
    let disputed_one_platform = vec![
        whole(stored("1212121212121212", 100, receipts::Verdict::Proven, &now, &def), true),
        whole(stored("1313131313131313", 200, receipts::Verdict::Failed, &now, &def), true),
    ];
    // A proven and a failed receipt in the directory on the key, on one platform, and a later one on older code: the
    // dispute decides it, not the latest receipt.
    let disputed_then_changed = vec![
        whole(stored("dddddddddddddddd", 100, receipts::Verdict::Proven, &now, &def), true),
        whole(stored("eeeeeeeeeeeeeeee", 150, receipts::Verdict::Failed, &now, &def), true),
        whole(stored("ffffffffffffffff", 300, receipts::Verdict::Proven, &before, &def), true),
    ];
    // A disputed pair on one platform beside a newer failure on another, which does not dispute: the failure answers.
    let failed_beside_dispute = vec![
        whole(stored("1414141414141414", 100, receipts::Verdict::Proven, &now, &def), true),
        whole(stored("1515151515151515", 200, receipts::Verdict::Failed, &now, &def), true),
        whole(Receipt { platform: "linux-x86_64".into(), ..stored("1616161616161616", 300, R::Failed, &now, &def) }, true),
    ];
    let rows: Vec<Row> = vec![
        (
            "a: a fresh check's receipt, with no --max-age",
            Check { fresh: Some(true), ..check() },
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![whole(proven_now.clone(), true)],
            plain(),
            CheckReport {
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                age_seconds: Some(45),
                ..unproven(Some(
                    "a fresh check counts its receipt only under --max-age: receipt 1111111111111111 is 45 s old",
                ))
            },
        ),
        (
            "a: this machine's receipt answers status with no made-here note, and --flaky-ok counts flaky",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![whole(proven_now.clone(), true)],
            Narrowing { flaky_ok: true, ..made_here.clone() },
            CheckReport {
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                covers: vec!["src".into()],
                flaky_counts: true,
                ..base()
            },
        ),
        (
            "a: a named other platform's failure beside this machine's pass fails the check, naming that receipt",
            two_platforms.clone(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![
                whole(stored("7171717171717171", 300, R::Proven, &now, &two_platforms_def), true),
                whole(Receipt { platform: "linux-x86_64".into(), ..stored("7272727272727272", 100, R::Failed, &now, &two_platforms_def) }, true),
            ],
            made_here.clone(),
            CheckReport {
                verdict: Verdict::Receipt(R::Failed),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("7272727272727272".into()),
                platform: Some("linux-x86_64".into()),
                covers: vec!["src".into()],
                others: vec![OtherReceipt {
                    platform: "linux-x86_64".into(),
                    verdict: R::Failed,
                    receipt: "7272727272727272".into(),
                }],
                ..base()
            },
        ),
        (
            "a: a check naming two platforms, proven on one",
            two_platforms.clone(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![whole(stored("7777777777777777", 100, receipts::Verdict::Proven, &now, &two_platforms_def), true)],
            plain(),
            CheckReport {
                owed: vec!["linux-x86_64".into()],
                ..unproven(Some("no proof from linux-x86_64: each platform the check names needs its own receipt"))
            },
        ),
        (
            "b: the covered code cannot be read",
            check(),
            &[],
            Err(unreadable),
            Err(unreadable),
            0,
            Vec::new(),
            plain(),
            unproven(Some(unreadable)),
        ),
        (
            "d: a shared receipt of the key",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![whole(proven_now.clone(), true)],
            plain(),
            CheckReport {
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                covers: vec!["src".into()],
                ..base()
            },
        ),
        (
            "e: a receipt of the key in the store only",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![whole(proven_now.clone(), false)],
            plain(),
            CheckReport {
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                in_store_only: true,
                ..unproven(Some(
                    "receipt 1111111111111111 is in this folder's store only: ccjin run writes it into validation/jin/",
                ))
            },
        ),
        (
            "f: the code changed since the latest receipt",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            1,
            vec![whole(stored("2222222222222222", 100, receipts::Verdict::Proven, &before, &def), true)],
            plain(),
            CheckReport {
                receipt: Some("2222222222222222".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                changed: vec!["src/a.rs".into(), "src/gone.rs".into()],
                ..unproven(None)
            },
        ),
        (
            "f: ccjin's reading of the cover and the runners crate's hash disagree",
            check(),
            &[],
            Ok((disagrees.hash.as_str(), &[])),
            Ok(&disagrees),
            1,
            vec![whole(stored("2222222222222222", 100, receipts::Verdict::Proven, &before, &def), true)],
            plain(),
            CheckReport {
                receipt: Some("2222222222222222".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                ..unproven(Some(
                    "ccjin cannot name what changed since receipt 2222222222222222: its reading of the cover and the \
                     runners crate's disagree",
                ))
            },
        ),
        (
            "f: the folder's entries cannot be read to name what changed",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Err(unreadable),
            1,
            vec![whole(stored("2222222222222222", 100, receipts::Verdict::Proven, &before, &def), true)],
            plain(),
            CheckReport {
                receipt: Some("2222222222222222".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                ..unproven(Some(
                    "ccjin cannot name what changed since receipt 2222222222222222: could not list the folder's \
                     files: git is not installed",
                ))
            },
        ),
        (
            "f: a package check names what changed in its own package",
            package.clone(),
            &[],
            Ok((package_covered.hash.as_str(), &app_package)),
            Ok(&package_covered),
            1,
            vec![whole(stored("6666666666666666", 100, receipts::Verdict::Proven, &app_before, &package_def), true)],
            plain(),
            CheckReport {
                receipt: Some("6666666666666666".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                changed: vec!["crates/app/src/lib.rs".into()],
                ..unproven(None)
            },
        ),
        (
            "f: the latest receipt's verdict does not answer",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![
                whole(proven_now.clone(), true),
                whole(stored("3333333333333333", 200, receipts::Verdict::Hung, &now, &def), true),
            ],
            plain(),
            CheckReport {
                receipt: Some("3333333333333333".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Hung)),
                ..unproven(Some("receipt 3333333333333333 is hung, which does not answer: ccjin run runs the check again"))
            },
        ),
        (
            "f: this machine's receipt is hung and a newer one made on a platform the check does not name is proven",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![
                whole(stored("8888888888888888", 100, receipts::Verdict::Hung, &now, &def), true),
                whole(foreign_proven, true),
            ],
            made_here,
            CheckReport {
                receipt: Some("8888888888888888".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Hung)),
                ..unproven(Some("receipt 8888888888888888 is hung, which does not answer: ccjin run runs the check again"))
            },
        ),
        (
            "g: the definition changed",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![
                whole(stored("4444444444444444", 300, receipts::Verdict::Proven, &now, &other_def), true),
                whole(stored("5555555555555555", 100, receipts::Verdict::Proven, &now, &other_def), true),
            ],
            plain(),
            CheckReport {
                receipt: Some("4444444444444444".into()),
                ..unproven(Some("the check's definition changed since receipt 4444444444444444"))
            },
        ),
        (
            "d: a measure's receipt keyed with its numbers answers; one keyed without them does not",
            measure.clone(),
            &measure_files,
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            vec![
                whole(stored("aaaaaaaaaaaaaaaa", 100, receipts::Verdict::Proven, &now, &measure_def), true),
                whole(stored("bbbbbbbbbbbbbbbb", 200, receipts::Verdict::Proven, &now, &measure_plain_def), true),
            ],
            Narrowing { max_age_ms: Some(60_000), ..plain() },
            CheckReport {
                age_seconds: Some(45),
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("aaaaaaaaaaaaaaaa".into()),
                platform: Some("macos-aarch64".into()),
                covers: vec!["src".into()],
                ..base()
            },
        ),
        ("h: no receipt", check(), &[], Ok((covered.hash.as_str(), &[])), Ok(&covered), 0, Vec::new(), plain(), unproven(None)),
        (
            "i: a check whose receipts on the key disagree is disputed, with the tests the reads name",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            disputed_then_changed,
            plain(),
            CheckReport {
                verdict: Verdict::Disputed,
                disputed: vec!["t_alpha".into()],
                reason: Some(
                    "receipts dddddddddddddddd (proven, macos-aarch64), eeeeeeeeeeeeeeee (failed, macos-aarch64) \
                     disagree on this code"
                        .into(),
                ),
                ..base()
            },
        ),
        (
            "i: a dispute whose receipts the reads name no test of",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            disputed_one_platform,
            plain(),
            CheckReport {
                verdict: Verdict::Disputed,
                reason: Some(
                    "receipts 1212121212121212 (proven, macos-aarch64), 1313131313131313 (failed, macos-aarch64) \
                     disagree on this code"
                        .into(),
                ),
                ..base()
            },
        ),
        (
            "i: a failure on another platform beside a dispute answers failed and still names the dispute",
            check(),
            &[],
            Ok((covered.hash.as_str(), &[])),
            Ok(&covered),
            0,
            failed_beside_dispute,
            plain(),
            CheckReport {
                verdict: Verdict::Receipt(R::Failed),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("1616161616161616".into()),
                platform: Some("linux-x86_64".into()),
                covers: vec!["src".into()],
                disputed: vec!["t_alpha".into()],
                reason: Some(
                    "t_alpha passed and failed on this code  receipts 1414141414141414 (proven, macos-aarch64), \
                     1515151515151515 (failed, macos-aarch64) disagree on this code"
                        .into(),
                ),
                ..base()
            },
        ),
    ];
    // The reads name `t_alpha` for the disputes that start with receipt dddddddddddddddd or 1414141414141414, and no
    // test for any other.
    let disputed_tests = |dispute: &receipts::Dispute| match dispute.receipts.first() {
        Some(first) if ["dddddddddddddddd", "1414141414141414"].contains(&first.id.as_str()) => vec!["t_alpha".to_string()],
        _ => Vec::new(),
    };
    // The row's covered code, whose entries are lent to check_status through the reads, which count each call.
    let read: Cell<Result<&[CoverEntry], &str>> = Cell::new(Err(""));
    let calls = Cell::new(0);
    let entries = || {
        calls.set(calls.get() + 1);
        read.get().map_err(String::from)
    };
    // No receipt from any other platform or tools: a row with no candidate under `here` says none was made here.
    let anywhere = |_: &Check| -> Vec<StoredReceipt> { Vec::new() };
    // Each receipt's file records the covered files the receipt holds.
    let files = |stood: &StoredReceipt| Ok(stood.receipt.code.files.clone());
    let reads = StatusReads {
        disputed_tests: &disputed_tests,
        entries: &entries,
        files: &files,
        digest: &receipts::entry_digest,
        anywhere: &anywhere,
    };
    for (name, check, files, hash, covered, entries_read, candidates, narrowing, expected) in rows {
        read.set(covered.map(|covered| covered.entries.as_slice()));
        calls.set(0);
        assert_eq!(check_status(&check, &CheckIndex::new(files), base(), hash, &candidates, &narrowing, &reads), expected, "{name}");
        assert_eq!(calls.get(), entries_read, "{name}: times the entries were read");
    }
}

#[test]
fn check_status_names_what_differs_when_no_receipt_here_answers() {
    let now = [file("src/a.rs", b"one")];
    let hash = code_hash(&now, &CoverRules::default());
    let def = check_definition_hash_with_index(&check(), &CheckIndex::new(&[]));
    let here = Narrowing {
        here: Some(Here { platform: "macos-aarch64".into(), tools: BTreeMap::from([("cargo".into(), "2.0".into())]) }),
        ..plain()
    };
    let named = |id: &str, reason: &str| CheckReport { receipt: Some(id.into()), reason: Some(reason.into()), ..base() };
    // name, the check's receipts from any platform and tools, the answer; no candidate is left in any row.
    let rows = [
        (
            "a: made on another platform",
            vec![whole(Receipt { platform: "linux-x86_64".into(), ..stored("a1a1a1a1a1a1a1a1", 100, R::Proven, &now, &def) }, true)],
            named(
                "a1a1a1a1a1a1a1a1",
                "no receipt for this code made here: receipt a1a1a1a1a1a1a1a1 (proven) was made on linux-x86_64, \
                 this machine is macos-aarch64",
            ),
        ),
        (
            "b: made here with another version of a tool",
            vec![whole(
                Receipt {
                    tools: BTreeMap::from([("cargo".into(), "1.0".into())]),
                    ..stored("b2b2b2b2b2b2b2b2", 100, R::Proven, &now, &def)
                },
                true,
            )],
            named(
                "b2b2b2b2b2b2b2b2",
                "no receipt for this code made here: receipt b2b2b2b2b2b2b2b2 (proven) records cargo 1.0, \
                 this machine has 2.0",
            ),
        ),
        (
            "c: no receipt anywhere",
            Vec::new(),
            CheckReport {
                reason: Some("no receipt for this code made here (macos-aarch64, with this machine's tool versions)".into()),
                ..base()
            },
        ),
    ];
    let disputed_tests = |_: &receipts::Dispute| Vec::new();
    let files = |stood: &StoredReceipt| Ok(stood.receipt.code.files.clone());
    for (name, receipts_anywhere, expected) in rows {
        // Declared in the loop, beside `anywhere`, as the reads take one lifetime for all three.
        let entries = || Err(String::from("no entries are read when no receipt is left"));
        let anywhere = |_: &Check| receipts_anywhere.clone();
        let reads = StatusReads {
            disputed_tests: &disputed_tests,
            entries: &entries,
            files: &files,
            digest: &receipts::entry_digest,
            anywhere: &anywhere,
        };
        assert_eq!(check_status(&check(), &CheckIndex::new(&[]), base(), Ok((hash.as_str(), &[])), &[], &here, &reads), expected, "{name}");
    }
}
