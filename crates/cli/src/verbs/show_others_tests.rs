use super::show_fixture::show_fixture;
use super::show_others::show_others;
use crate::json::json_text;
use receipts::{Answer, Receipt, Verdict};

#[test]
fn show_others_gives_one_line_and_one_object_per_other_platform_in_order() {
    let on = |platform: &str, id: &str, verdict: Verdict| {
        let mut receipt = Receipt { platform: platform.into(), id: id.into(), ..show_fixture(true) };
        receipt.outcome.verdict = verdict;
        Answer { receipt, in_directory: true }
    };
    // name, others, text, JSON
    let rows = [
        ("none", vec![], "", "[]"),
        (
            "two, in the order given",
            vec![on("linux-x86_64", "1111111111111111", Verdict::Failed), on("freebsd-x86_64", "2222222222222222", Verdict::NoTests)],
            "other    linux-x86_64  failed  receipt 1111111111111111\nother    freebsd-x86_64  no tests  receipt 2222222222222222\n",
            r#"[{"platform":"linux-x86_64","verdict":"failed","receipt":"1111111111111111"},{"platform":"freebsd-x86_64","verdict":"no tests","receipt":"2222222222222222"}]"#,
        ),
    ];
    for (name, others, text, json) in rows {
        let (got_text, got_json) = show_others(&others);
        assert_eq!((got_text.as_str(), json_text(&got_json).as_str()), (text, json), "{name}");
    }
}
