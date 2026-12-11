use super::show_fixture::show_fixture;
use super::show_not_answering::show_not_answering;
use crate::json::{json_text, JsonValue};
use receipts::Verdict;

#[test]
fn show_not_answering_names_the_newest_receipt_its_verdict_and_reason() {
    // name, verdict, reason, the receipt's text line, its JSON members as an object
    let rows = [
        (
            "broken with a reason",
            Verdict::Broken,
            "cargo: not found\nexit 127",
            "ccjin: no receipt answers check search-unit on this machine: its newest receipt 8b21d04c7e11a3f2 (broken) \
             answers nothing: cargo: not found; exit 127\n",
            r#"{"error":"no receipt answers check search-unit on this machine","receipt":"8b21d04c7e11a3f2","verdict":"broken","reason":"cargo: not found\nexit 127"}"#,
        ),
        (
            "hung",
            Verdict::Hung,
            "killed after 600 s",
            "ccjin: no receipt answers check search-unit on this machine: its newest receipt 8b21d04c7e11a3f2 (hung) \
             answers nothing: killed after 600 s\n",
            r#"{"error":"no receipt answers check search-unit on this machine","receipt":"8b21d04c7e11a3f2","verdict":"hung","reason":"killed after 600 s"}"#,
        ),
        (
            "no reason",
            Verdict::NoTests,
            "",
            "ccjin: no receipt answers check search-unit on this machine: its newest receipt 8b21d04c7e11a3f2 (no tests) \
             answers nothing\n",
            r#"{"error":"no receipt answers check search-unit on this machine","receipt":"8b21d04c7e11a3f2","verdict":"no tests","reason":null}"#,
        ),
    ];
    for (name, verdict, reason, plain, members) in rows {
        let mut receipt = show_fixture(false);
        receipt.outcome.verdict = verdict;
        receipt.outcome.reason = reason.into();
        let (got_plain, got_members, next) = show_not_answering("search-unit", &receipt);
        assert_eq!(got_plain, plain, "{name}");
        assert_eq!(json_text(&JsonValue::Obj(got_members)), members, "{name}");
        assert_eq!(next, "ccjin run search-unit", "{name}");
    }
    assert_eq!(show_not_answering("a b", &show_fixture(false)).2, "ccjin run 'a b'");
}
