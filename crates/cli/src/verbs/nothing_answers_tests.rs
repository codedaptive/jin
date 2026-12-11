use super::nothing_answers::nothing_answers;
use super::show_fixture::show_fixture;
use crate::json::JsonValue;
use crate::seam::Shown;
use receipts::Dispute;

/// One row: the fresh record, then the text, members and next step expected.
type Row = (Shown, &'static str, Vec<(&'static str, JsonValue)>, &'static str);

/// The proven fixture as a fresh check's record `age_ms` old, with `dispute` and its tests.
fn fresh(id: &str, age_ms: u64, dispute: Option<Dispute>, disputed_tests: Vec<String>) -> Shown {
    let mut receipt = show_fixture(true);
    receipt.id = id.into();
    Shown {
        receipt,
        folder: Some("validation/jin/demo".into()),
        log: None,
        tests: None,
        for_check: true,
        disputed: false,
        owed: vec![],
        fresh_age_ms: Some(age_ms),
        dispute,
        disputed_tests,
        others: vec![],
        flaky_counts: false,
        unmatched: None,
        not_answering: false,
        numbers: vec![],
        adhoc: vec![],
    }
}

#[test]
fn nothing_answers_names_a_fresh_checks_newest_receipt_with_its_age() {
    let fresh_line = "ccjin: nothing answers for demo: a fresh check is always run; its receipt is a record with an age, \
                      not an answer\n";
    let error = ("error", JsonValue::Str("nothing answers for demo".into()));
    let dispute = Dispute { receipts: vec![show_fixture(true), show_fixture(false)] };
    let mut uncounted = show_fixture(true);
    uncounted.check.kind = "command".into();
    uncounted.tests = Default::default();
    let command_dispute = Dispute { receipts: vec![uncounted, show_fixture(false)] };
    let reason = "receipts 0123456789abcdef (proven, macos-arm64), 8b21d04c7e11a3f2 (failed, macos-arm64) disagree on \
                  this code";
    let rows: Vec<Row> = vec![
        (
            fresh("0123456789abcdef", 7_200_000, None, vec![]),
            fresh_line,
            vec![
                error.clone(),
                ("fresh", JsonValue::Bool(true)),
                ("receipt", JsonValue::Str("0123456789abcdef".into())),
                ("age_seconds", JsonValue::Int(7200)),
            ],
            "newest receipt 0123456789abcdef, 2 h old: ccjin run demo",
        ),
        (
            fresh("fedcba9876543210", 59_000, None, vec![]),
            fresh_line,
            vec![
                error.clone(),
                ("fresh", JsonValue::Bool(true)),
                ("receipt", JsonValue::Str("fedcba9876543210".into())),
                ("age_seconds", JsonValue::Int(59)),
            ],
            "newest receipt fedcba9876543210, 59 s old: ccjin run demo",
        ),
        (
            fresh("8b21d04c7e11a3f2", 7_200_000, Some(dispute), vec!["t_alpha".into(), "t_beta".into()]),
            "ccjin: nothing answers for demo: a fresh check is always run; its receipt is a record with an age, not an \
             answer\ndisputed: t_alpha, t_beta passed and failed on this code  receipts 0123456789abcdef (proven, \
             macos-arm64), 8b21d04c7e11a3f2 (failed, macos-arm64) disagree on this code\n",
            vec![
                error.clone(),
                ("fresh", JsonValue::Bool(true)),
                ("receipt", JsonValue::Str("8b21d04c7e11a3f2".into())),
                ("age_seconds", JsonValue::Int(7200)),
                ("disputed", JsonValue::Bool(true)),
                ("disputed_tests", JsonValue::Arr(vec![JsonValue::Str("t_alpha".into()), JsonValue::Str("t_beta".into())])),
                ("dispute", JsonValue::Str(reason.into())),
            ],
            "newest receipt 8b21d04c7e11a3f2, 2 h old: ccjin run demo",
        ),
        (
            fresh("8b21d04c7e11a3f2", 7_200_000, Some(command_dispute), vec!["t_alpha".into()]),
            "ccjin: nothing answers for demo: a fresh check is always run; its receipt is a record with an age, not an \
             answer\ndisputed: not counted  receipts 0123456789abcdef (proven, macos-arm64), 8b21d04c7e11a3f2 \
             (failed, macos-arm64) disagree on this code\n",
            vec![
                error,
                ("fresh", JsonValue::Bool(true)),
                ("receipt", JsonValue::Str("8b21d04c7e11a3f2".into())),
                ("age_seconds", JsonValue::Int(7200)),
                ("disputed", JsonValue::Bool(true)),
                ("tests", JsonValue::Obj(vec![("not_counted".into(), JsonValue::Bool(true))])),
                ("disputed_tests", JsonValue::Arr(vec![])),
                ("dispute", JsonValue::Str(reason.into())),
            ],
            "newest receipt 8b21d04c7e11a3f2, 2 h old: ccjin run demo",
        ),
    ];
    for (shown, plain, members, next) in rows {
        let (got_plain, got_members, got_next) = nothing_answers("demo", Some(&shown));
        let members: Vec<(String, JsonValue)> = members.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        let id = &shown.receipt.id;
        assert_eq!(got_plain, plain, "{id}");
        assert_eq!(got_members, members, "{id}");
        assert_eq!(got_next, next, "{id}");
    }
    let shown = fresh("0123456789abcdef", 7_200_000, None, vec![]);
    assert_eq!(
        nothing_answers("it's", Some(&shown)).2,
        "newest receipt 0123456789abcdef, 2 h old: ccjin run 'it'\\''s'"
    );
}
