use std::collections::BTreeMap;

use checks::{Check, CheckFile, Cover, Kind};
use receipts::{
    check_definition_hash_with, code_hash, file_digests, CheckPart, CodePart, CoverEntry, CoverRules, EntryContent, Here,
    LogPart, Narrowing, Outcome, Receipt, RunScope, SignatureStatus, StoredReceipt, TestsPart, TimePart,
};
use runners::CoveredCode;

use super::{check_status, StatusReads};
use crate::report::{CheckReport, TestCounts, Verdict};
use receipts::Verdict as R;

fn check() -> Check {
    Check {
        id: "unit".into(),
        file: "tensile.toml".into(),
        line: 1,
        col: 1,
        run: vec!["make".into(), "test".into()],
        kind: Kind::Test,
        runner: None,
        cover: Cover::Paths(vec!["src".into()]),
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: Vec::new(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: bytes.to_vec() } }
}

/// A receipt made on `code` (the entries it covered) for the definition hash `definition`.
// Every field is set today; the base keeps this literal building when receipts adds a field.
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
        ..Default::default()
    }
}

/// A case: its name, the check, the check files it was read from, its covered code or why it could not be read, its
/// receipts, the narrowing asked under, the answer.
type Row<'a> =
    (&'a str, Check, &'a [CheckFile], Result<&'a CoveredCode, &'a str>, Vec<StoredReceipt>, Narrowing, CheckReport);

/// Nothing narrowed, asked 45 s after a receipt that starts at 100 ms.
// Every field is set today; the base keeps this literal building when receipts adds a field.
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
    // A hash taken over the whole folder, not over what cover_of says the check covers.
    let disagrees = CoveredCode { entries: folder.clone(), hash: code_hash(&folder, &CoverRules::default()) };
    let unreadable = "could not list the folder's files: git is not installed";
    let before = [file("src/a.rs", b"old"), file("src/gone.rs", b"gone")];
    let def = check_definition_hash_with(&check(), &[]);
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
    let package_def = check_definition_hash_with(&package, &[]);
    let two_platforms = Check { platforms: vec!["macos-aarch64".into(), "linux-x86_64".into()], ..check() };
    let two_platforms_def = check_definition_hash_with(&two_platforms, &[]);
    let elsewhere = Narrowing {
        here: Some(Here { platform: "linux-x86_64".into(), tools: BTreeMap::new() }),
        ..plain()
    };
    let made_here = Narrowing {
        here: Some(Here { platform: "macos-aarch64".into(), tools: BTreeMap::new() }),
        ..plain()
    };
    // A measure with numbers, read from real check file text: its key's definition hash carries the numbers. A
    // measure is fresh, so its receipt counts only under --max-age.
    let measure_text = "[[check]]\nid = \"unit\"\nrun = \"bench.sh\"\nkind = \"measure\"\n\
                        numbers = { p50_ms = { max = 40 } }\n";
    let measure_files = [CheckFile { path: "tensile.toml".into(), text: measure_text.into() }];
    let measure = checks::read_checks(&measure_files, &|_| true).checks.remove(0);
    let measure_def = check_definition_hash_with(&measure, &measure_files);
    // The hash with no numbers: SHA-256 of the measure's definition alone.
    let measure_plain_def = receipts::sha256_hex(&checks::definition_with_numbers(&measure, &[]));
    let foreign_proven =
        Receipt { platform: "linux-x86_64".into(), ..stored("9999999999999999", 200, R::Proven, &now, &def) };
    let signed = Check { signed: true, ..check() };
    let signed_def = check_definition_hash_with(&signed, &[]);
    // A disputed pair on one platform, whose tests the reads name none of.
    let disputed_one_platform = vec![
        whole(stored("1212121212121212", 100, receipts::Verdict::Proven, &now, &def), true),
        whole(stored("1313131313131313", 200, receipts::Verdict::Failed, &now, &def), true),
    ];
    // A proven and a failed receipt in the directory on the key, on one platform, and a later one on older code: the
    // dispute decides it, not the latest receipt.
    let disputed_then_changed = vec![
        whole(stored("dddddddddddddddd", 100, receipts::Verdict::Proven, &now, &signed_def), true),
        whole(stored("eeeeeeeeeeeeeeee", 150, receipts::Verdict::Failed, &now, &signed_def), true),
        whole(stored("ffffffffffffffff", 300, receipts::Verdict::Proven, &before, &signed_def), true),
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
            Ok(&covered),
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
            "a: under --here, the receipt was made on another platform",
            check(),
            &[],
            Ok(&covered),
            vec![whole(proven_now.clone(), true)],
            elsewhere,
            CheckReport {
                here: true,
                ..unproven(Some(
                    "no receipt for this code made here (linux-x86_64, with this machine's tool versions)",
                ))
            },
        ),
        (
            "a: a check naming two platforms, proven on one",
            two_platforms.clone(),
            &[],
            Ok(&covered),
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
            Vec::new(),
            plain(),
            unproven(Some(unreadable)),
        ),
        (
            "d: a shared receipt of the key",
            check(),
            &[],
            Ok(&covered),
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
            Ok(&covered),
            vec![whole(proven_now.clone(), false)],
            plain(),
            CheckReport {
                receipt: Some("1111111111111111".into()),
                platform: Some("macos-aarch64".into()),
                in_store_only: true,
                ..unproven(Some(
                    "receipt 1111111111111111 is in this folder's store only: tn run writes it into validation/tensile/",
                ))
            },
        ),
        (
            "f: the code changed since the latest receipt",
            check(),
            &[],
            Ok(&covered),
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
            "f: tn's reading of the cover and the runners crate's hash disagree",
            check(),
            &[],
            Ok(&disagrees),
            vec![whole(stored("2222222222222222", 100, receipts::Verdict::Proven, &before, &def), true)],
            plain(),
            CheckReport {
                receipt: Some("2222222222222222".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                ..unproven(Some(
                    "tn cannot name what changed since receipt 2222222222222222: its reading of the cover and the \
                     runners crate's disagree",
                ))
            },
        ),
        (
            "f: a package check names what changed in its own package",
            package.clone(),
            &[],
            Ok(&package_covered),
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
            Ok(&covered),
            vec![
                whole(proven_now.clone(), true),
                whole(stored("3333333333333333", 200, receipts::Verdict::Hung, &now, &def), true),
            ],
            plain(),
            CheckReport {
                receipt: Some("3333333333333333".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Hung)),
                ..unproven(Some("receipt 3333333333333333 is hung, which does not answer: tn run runs the check again"))
            },
        ),
        (
            "f: under --here, the receipt made here is hung and a newer one made elsewhere is proven",
            check(),
            &[],
            Ok(&covered),
            vec![
                whole(stored("8888888888888888", 100, receipts::Verdict::Hung, &now, &def), true),
                whole(foreign_proven, true),
            ],
            made_here,
            CheckReport {
                here: true,
                receipt: Some("8888888888888888".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Hung)),
                ..unproven(Some("receipt 8888888888888888 is hung, which does not answer: tn run runs the check again"))
            },
        ),
        (
            "g: the definition changed",
            check(),
            &[],
            Ok(&covered),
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
            Ok(&covered),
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
        ("h: no receipt", check(), &[], Ok(&covered), Vec::new(), plain(), unproven(None)),
        (
            "s: a signed check answered by an unsigned receipt shows its signature",
            signed.clone(),
            &[],
            Ok(&covered),
            vec![whole(stored("cccccccccccccccc", 100, receipts::Verdict::Proven, &now, &signed_def), true)],
            plain(),
            CheckReport {
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("cccccccccccccccc".into()),
                platform: Some("macos-aarch64".into()),
                covers: vec!["src".into()],
                signature: Some("unsigned".into()),
                ..base()
            },
        ),
        (
            "s: the same check not signed shows none",
            check(),
            &[],
            Ok(&covered),
            vec![whole(stored("cccccccccccccccc", 100, receipts::Verdict::Proven, &now, &def), true)],
            plain(),
            CheckReport {
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 3, failed: 0, skipped: 0 }),
                receipt: Some("cccccccccccccccc".into()),
                platform: Some("macos-aarch64".into()),
                covers: vec!["src".into()],
                ..base()
            },
        ),
        (
            "s: a signed check naming its latest receipt, on code since changed, shows no signature",
            signed.clone(),
            &[],
            Ok(&covered),
            vec![whole(stored("abababababababab", 100, receipts::Verdict::Proven, &before, &signed_def), true)],
            plain(),
            CheckReport {
                receipt: Some("abababababababab".into()),
                platform: Some("macos-aarch64".into()),
                receipt_verdict: Some(Verdict::Receipt(R::Proven)),
                changed: vec!["src/a.rs".into(), "src/gone.rs".into()],
                ..unproven(None)
            },
        ),
        (
            "i: a signed check whose receipts on the key disagree is disputed, with the tests the reads name and no \
             signature",
            signed,
            &[],
            Ok(&covered),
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
            Ok(&covered),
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
            Ok(&covered),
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
    // Receipt abababababababab is signed by a trusted key, so its word would show if it leaked; every other receipt
    // is unsigned. The reads name `t_alpha` for the disputes that start with receipt dddddddddddddddd or
    // 1414141414141414, and no test for any other.
    let signature = |stored: &StoredReceipt| match stored.receipt.id.as_str() {
        "abababababababab" => SignatureStatus::Valid,
        _ => SignatureStatus::Unsigned,
    };
    let disputed_tests = |dispute: &receipts::Dispute| match dispute.receipts.first() {
        Some(first) if ["dddddddddddddddd", "1414141414141414"].contains(&first.id.as_str()) => vec!["t_alpha".to_string()],
        _ => Vec::new(),
    };
    let reads = StatusReads { signature: &signature, disputed_tests: &disputed_tests };
    for (name, check, files, covered, candidates, narrowing, expected) in rows {
        assert_eq!(check_status(&check, files, base(), covered, &candidates, &narrowing, &reads), expected, "{name}");
    }
}
