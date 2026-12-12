use super::{check_json, CheckReport, FailingTest, OtherReceipt, TestCounts, Verdict};
use crate::json::{json_text, JsonValue};
use receipts::{DurationWord, Number, Verdict as R};

#[test]
fn every_none_is_null_and_keys_keep_the_declared_order() {
    for (name, report, expected) in [
        ("not counted", CheckReport { not_counted: true, ..CheckReport::default() }, r#"{"not_counted":true}"#),
        (
            "counted",
            CheckReport { tests: Some(TestCounts { passed: 1, failed: 2, skipped: 3 }), ..CheckReport::default() },
            r#"{"passed":1,"failed":2,"skipped":3}"#,
        ),
    ] {
        let JsonValue::Obj(members) = check_json(&report) else { panic!("check is not an object") };
        let tests = &members.iter().find(|(key, _)| key == "tests").unwrap().1;
        assert_eq!(json_text(tests), expected, "{name}");
    }
    let empty = CheckReport { verdict: Verdict::Receipt(R::Failed), log_tail: Some(vec![]), ..CheckReport::default() };
    assert!(json_text(&check_json(&empty)).contains(r#""failures":[],"log_tail":[],"flaky":[]"#));
    let unknown = CheckReport { changed_not_known: true, ..CheckReport::default() };
    assert!(json_text(&check_json(&unknown)).contains(r#""changed":[],"changed_not_known":true,"#));
    assert_eq!(
        json_text(&check_json(&CheckReport { kind: "measure".into(), ..CheckReport::default() })),
        concat!(
            r#"{"id":"","kind":"measure","level":null,"verdict":"unproven","tests":null,"receipt":null,"#,
            r#""receipt_file":null,"moved_results":null,"answered":false,"ran_seconds":null,"ran_duration":null,"failures":[],"#,
            r#""flaky":[],"gone":[],"reason":null,"missing_tool":null,"changed":[],"changed_not_known":false,"receipt_verdict":null,"#,
            r#""platform":null,"covers":[],"local":false,"in_store_only":false,"age_seconds":null,"here":false,"proof":null,"#,
            r#""disputed":[],"owed":[],"others":[],"replaces":[],"settles":[],"numbers":[],"notes":[],"caller_env":[]}"#
        )
    );
}

#[test]
fn every_field_present() {
    let c = CheckReport {
        id: "search-unit".to_string(),
        kind: "test".to_string(),
        level: Some("unit".to_string()),
        verdict: Verdict::Receipt(R::NotAvailable),
        tests: Some(TestCounts { passed: 86, failed: 2, skipped: 1 }),
        not_counted: false,
        receipt: Some("8b21d04c7e11a3f2".to_string()),
        receipt_file: Some("validation/jin/search-unit/8b21d04c7e11a3f2.json".to_string()),
        moved_results: Some(".jin/moved-results/1700000000000/results.xml".to_string()),
        answered: true,
        ran_seconds: Some(41),
        ran_duration: Some(DurationWord::Measured),
        failures: vec![FailingTest {
            name: "t".to_string(),
            place: "a.py:5".to_string(),
            message: "assert 3 == 4".to_string(),
        }],
        flaky: vec![FailingTest {
            name: "u".to_string(),
            place: "b.py:8".to_string(),
            message: "timed out".to_string(),
        }],
        gone: vec!["t_beta".to_string(), "t_gamma".to_string()],
        reason: Some("why".to_string()),
        missing_tool: Some("docker".to_string()),
        changed: vec!["a.py".to_string(), "b.py".to_string()],
        changed_not_known: false,
        changed_since: Some(OtherReceipt { platform: "macos-arm64".into(), verdict: R::Proven, receipt: "abc".into() }),
        receipt_verdict: Some(Verdict::Receipt(R::NoTests)),
        platform: Some("macos-arm64".to_string()),
        covers: vec!["store/".to_string(), "Cargo.lock".to_string()],
        local: true,
        adhoc: vec!["cargo".to_string(), "test".to_string()],
        in_store_only: true,
        age_seconds: Some(3600),
        here: true,
        local_proof: true,
        disputed: vec!["t_alpha".to_string(), "t_delta".to_string()],
        owed: vec!["linux-x86_64".to_string(), "windows-x86_64".to_string()],
        others: vec![OtherReceipt {
            platform: "linux-x86_64".to_string(),
            verdict: R::NoTests,
            receipt: "5d0e7a1c9b3f2468".to_string(),
        }],
        replaces: vec!["3fa9c2e1b07d55a0".to_string(), "8b21d04c7e11a3f2".to_string()],
        settles: vec!["8b21d04c7e11a3f2".to_string()],
        numbers: vec![Number { name: "speed".to_string(), value: 2.5, unit: "ms".to_string() }],
        notes: vec!["jin.toml:5:11  covers \"out/*.rs\" matches no checked-out file".to_string()],
        caller_env: vec!["MODEL_DIR".to_string(), "TOKENIZER_DIR".to_string()],
        flaky_counts: true,
        not_receipts: vec!["validation/jin/search-unit/0123456789abcdef.json".to_string()],
        rerun: Some(receipts::Mismatch::Platform {
            recorded: "linux-x86_64".to_string(),
            current: "macos-arm64".to_string(),
        }),
        log_tail: Some(vec!["first line".into(), "last line".into()]),
        whole_output: Some("ccjin show 8b21d04c7e11a3f2 --log".into()),
    };
    assert_eq!(
        json_text(&check_json(&c)),
        concat!(
            r#"{"id":"search-unit","kind":"test","level":"unit","verdict":"not available","#,
            r#""tests":{"passed":86,"failed":2,"skipped":1},"receipt":"8b21d04c7e11a3f2","#,
            r#""receipt_file":"validation/jin/search-unit/8b21d04c7e11a3f2.json","#,
            r#""moved_results":".jin/moved-results/1700000000000/results.xml","answered":true,"#,
            r#""ran_seconds":41,"ran_duration":"measured","#,
            r#""failures":[{"name":"t","place":"a.py:5","message":"assert 3 == 4"}],"#,
            r#""log_tail":["first line","last line"],"#,
            r#""flaky":[{"name":"u","place":"b.py:8","message":"timed out"}],"gone":["t_beta","t_gamma"],"#,
            r#""reason":"why","missing_tool":"docker","changed":["a.py","b.py"],"changed_not_known":false,"receipt_verdict":"no tests","#,
            r#""platform":"macos-arm64","covers":["store/","Cargo.lock"],"local":true,"#,
            r#""in_store_only":true,"age_seconds":3600,"here":true,"proof":"local","#,
            r#""disputed":["t_alpha","t_delta"],"owed":["linux-x86_64","windows-x86_64"],"#,
            r#""others":[{"platform":"linux-x86_64","verdict":"no tests","receipt":"5d0e7a1c9b3f2468"}],"#,
            r#""replaces":["3fa9c2e1b07d55a0","8b21d04c7e11a3f2"],"settles":["8b21d04c7e11a3f2"],"#,
            r#""numbers":[{"name":"speed","value":2.5,"unit":"ms"}],"#,
            r#""notes":["jin.toml:5:11  covers \"out/*.rs\" matches no checked-out file"],"#,
            r#""caller_env":["MODEL_DIR","TOKENIZER_DIR"]}"#
        )
    );
}
