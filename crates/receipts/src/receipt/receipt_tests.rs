use super::fixture_receipt::{fixture_receipt, FIXTURE_ID, FIXTURE_TEXT};
use super::{receipt_id, receipt_text_without_id, verdict_answers, Receipt, Verdict};

#[test]
fn its_default_is_blank_and_broken_and_struct_update_keeps_the_rest() {
    let blank = Receipt::default();
    let named = Receipt { id: "x".into(), ..Default::default() };
    let rows = [
        ("default id", blank.id.as_str(), ""),
        ("updated id", named.id.as_str(), "x"),
        ("updated platform", named.platform.as_str(), ""),
        ("updated check id", named.check.id.as_str(), ""),
    ];
    for (row, got, want) in rows {
        assert_eq!(got, want, "{row}");
    }
    assert_eq!(Receipt { id: String::new(), ..named }, blank, "struct update changed only id");
    assert_eq!(blank.time.started_ms, 0);
    assert_eq!(blank.outcome.verdict, Verdict::Broken);
    assert!(!verdict_answers(blank.outcome.verdict), "a default receipt never answers");
}

#[test]
fn its_json_has_the_contract_keys_and_reads_back_whole() {
    let mut expected: serde_json::Value = serde_json::from_str(FIXTURE_TEXT).unwrap();
    expected["id"] = serde_json::json!("");
    let receipt = fixture_receipt();
    assert_eq!(serde_json::to_value(&receipt).unwrap(), expected);
    let back: Receipt = serde_json::from_value(expected).unwrap();
    assert_eq!(back, receipt);
}

#[test]
fn build_and_signature_are_left_out_when_none_and_written_when_set() {
    let unsigned = serde_json::to_value(fixture_receipt()).unwrap();
    assert!(unsigned.get("build").is_none() && unsigned.get("signature").is_none(), "{unsigned}");
    let signed = Receipt { build: Some("b1".into()), signature: Some("s1".into()), ..fixture_receipt() };
    let value = serde_json::to_value(&signed).unwrap();
    assert_eq!((&value["build"], &value["signature"]), (&serde_json::json!("b1"), &serde_json::json!("s1")));
    assert_eq!(serde_json::from_value::<Receipt>(value).unwrap(), signed);
}

#[test]
fn an_only_runs_names_are_in_the_text_and_the_id_only_when_present() {
    // The fixture as an `--only` run of t::a and t::b (spec s7 `selection` row), written out by hand.
    const ONLY_TEXT: &str = concat!(
        r#"{"check":{"definition":{"command":"cargo test"},"definition_hash":"ab12","id":"unit","kind":"test","level":"unit"},"#,
        r#""code":{"after":"beef","before":"c0de","clean":true,"commit":null,"cover":"whole","files":{"src/a.rs":"d1"},"paths":["src"],"sealed":false},"#,
        r#""log":{"chars":10,"hash":"ffee"},"machine":"m1","only":["t::a","t::b"],"#,
        r#""outcome":{"exit_code":0,"reason":"no tests ran","verdict":"no tests"},"platform":"linux-x86_64","selection":"only","#,
        r#""tests":{"earlier_list":null,"failed":1,"failures":[{"message":"boom","name":"t::x","place":"src/a.rs:3"}],"list":"0011","missing":["t::gone"],"passed":0,"skipped":2},"#,
        r#""time":{"build_seconds":null,"cpu_seconds":0.25,"load":2.0,"started_ms":1000,"wall_seconds":1.5},"#,
        r#""tools":{"cargo":"1.80.0"}}"#,
    );
    let only = Receipt {
        selection: "only".into(),
        only: Some(vec!["t::a".into(), "t::b".into()]),
        ..fixture_receipt()
    };
    // Each row: case, receipt, its text without id, its id (`shasum -a 256` of the text, first 16 hex).
    let rows = [
        ("without names: today's text and id", fixture_receipt(), FIXTURE_TEXT, FIXTURE_ID),
        ("with names", only, ONLY_TEXT, "ee8ef6a95d2a84c9"),
    ];
    for (case, receipt, text, id) in rows {
        assert_eq!(receipt_text_without_id(&receipt), text, "{case}");
        assert_eq!(receipt_id(&receipt), id, "{case}");
        let back: Receipt = serde_json::from_str(&serde_json::to_string(&receipt).unwrap()).unwrap();
        assert_eq!(back, receipt, "{case}: reads back");
    }
}
