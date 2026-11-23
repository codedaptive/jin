use super::nothing_answers::nothing_answers;
use crate::json::JsonValue;

/// One row: the fresh receipt and its age in ms, then the text, members and next step expected.
type Row = (Option<(&'static str, u64)>, &'static str, Vec<(&'static str, JsonValue)>, &'static str);

#[test]
fn nothing_answers_names_a_fresh_checks_newest_receipt_with_its_age() {
    let fresh = "tn: nothing answers for demo: a fresh check is always run; its receipt is a record with an age, not an \
                 answer\n";
    let error = ("error", JsonValue::Str("nothing answers for demo".into()));
    let rows: Vec<Row> = vec![
        (
            Some(("0123456789abcdef", 7_200_000)),
            fresh,
            vec![
                error.clone(),
                ("fresh", JsonValue::Bool(true)),
                ("receipt", JsonValue::Str("0123456789abcdef".into())),
                ("age_seconds", JsonValue::Int(7200)),
            ],
            "newest receipt 0123456789abcdef, 2 h old: tn run demo",
        ),
        (
            Some(("fedcba9876543210", 59_000)),
            fresh,
            vec![
                error,
                ("fresh", JsonValue::Bool(true)),
                ("receipt", JsonValue::Str("fedcba9876543210".into())),
                ("age_seconds", JsonValue::Int(59)),
            ],
            "newest receipt fedcba9876543210, 59 s old: tn run demo",
        ),
    ];
    for (newest, plain, members, next) in rows {
        let (got_plain, got_members, got_next) = nothing_answers("demo", newest);
        let members: Vec<(String, JsonValue)> = members.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        assert_eq!(got_plain, plain, "{newest:?}");
        assert_eq!(got_members, members, "{newest:?}");
        assert_eq!(got_next, next, "{newest:?}");
    }
}
