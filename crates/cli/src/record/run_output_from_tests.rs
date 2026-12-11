use std::path::PathBuf;

use receipts::{FullReceipt, LogPart, Outcome, Repeated, ReproducesPart, RunScope, ScrubContext, TimeAnswer, Verdict};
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
        log: LogPart::default(),
        build: TimeAnswer::NotObserved,
        scrub: ScrubContext { repo_root: PathBuf::from("/repo"), host_name: "box".into(), env_values: Vec::new() },
        outside: Vec::new(),
        caller_env: Default::default(),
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
    let out = run_output_from(full, &run, inputs()).expect("every value is finite");
    let text: Value = serde_json::from_str(&out.sealed.text).expect("the sealed text is JSON");
    assert_eq!(text["reproduces"], json!({ "repeats": { "receipt": "0123456789abcdef" }, "tolerance": 0.1, "agreed": false }));
}
