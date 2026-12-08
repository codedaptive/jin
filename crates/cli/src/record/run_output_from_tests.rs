use std::path::PathBuf;

use receipts::{FullReceipt, Outcome, Repeated, ReproducesPart, RunScope, ScrubContext, Verdict};
use runners::CheckRun;
use serde_json::{json, Value};

use super::fixture_receipt::receipt;
use super::{run_output_from, RunInputs};

fn inputs() -> RunInputs {
    RunInputs {
        scope: RunScope::Whole,
        started_ms: 1,
        platform: "linux-x86_64".into(),
        machine: "m1".into(),
        tools: Default::default(),
        commit: None,
        clean: None,
        sealed: false,
        earlier_list: None,
        replaces: Vec::new(),
        settles: Vec::new(),
        numbers: Vec::new(),
        log: PathBuf::new(),
        scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
    }
}

#[test]
// The rest keeps these FullReceipt literals building when FullReceipt gains a field.
#[allow(clippy::needless_update)]
fn run_output_from_seals_the_reproduces_part_into_the_text() {
    let full = FullReceipt {
        receipt: receipt(Verdict::Proven, "", 1.0, 0),
        numbers: Vec::new(),
        reproduces: Some(ReproducesPart {
            repeats: Repeated::Receipt("0123456789abcdef".into()),
            tolerance: 0.1,
            agreed: false,
        }),
        replaces: Vec::new(),
        skipped_tests: Vec::new(),
        ..Default::default()
    };
    let run = CheckRun {
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        code_before: Some("c0de".into()),
        code_after: Some("c0de".into()),
        ..CheckRun::default()
    };
    let out = run_output_from(full, &run, inputs(), Vec::new()).expect("every value is finite");
    let text: Value = serde_json::from_str(&out.sealed.text).expect("the sealed text is JSON");
    assert_eq!(text["reproduces"], json!({ "repeats": { "receipt": "0123456789abcdef" }, "tolerance": 0.1, "agreed": false }));

    let cases: [(&str, &[u8], u64, &str); 3] = [
        ("empty", b"", 0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("invalid UTF-8", b"a\xffb", 3, "01ce0241d2a0e71a4fecd5a8d71157fe2787197732fc15d889cbcf36c38e3c68"),
        ("multibyte UTF-8", "héllo\n".as_bytes(), 6, "b95becd154aa095f76c4ca47a5aeb8350d6dfcb838404edfc9dae06628de938d"),
    ];
    let mut failures = Vec::new();
    for (name, log, chars, hash) in cases {
        if std::panic::catch_unwind(|| {
            let full = FullReceipt {
                receipt: receipt(Verdict::Proven, "", 1.0, 0),
                numbers: Vec::new(), reproduces: None, replaces: Vec::new(), skipped_tests: Vec::new(),
                ..Default::default()
            };
            let out = run_output_from(full, &run, inputs(), log.to_vec()).unwrap();
            assert_eq!(out.sealed.receipt.log.chars, chars, "{name}");
            assert_eq!(out.sealed.receipt.log.hash, hash, "{name}");
            let text: Value = serde_json::from_str(&out.sealed.text).unwrap();
            assert_eq!(text["log"]["chars"], chars, "{name}");
            assert_eq!(text["log"]["hash"], hash, "{name}");
            assert_eq!(out.log, log, "{name}");
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "log cases failed: {failures:?}");
}
