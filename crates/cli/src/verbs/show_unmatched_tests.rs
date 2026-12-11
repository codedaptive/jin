use super::show_fixture::show_fixture;
use super::show_unmatched::show_unmatched;
use crate::json::{json_text, JsonValue};
use receipts::Mismatch;

#[test]
fn show_unmatched_names_the_receipt_its_verdict_and_what_differs() {
    let step = "ccjin run search-unit, or to see it: ccjin show search-unit --anywhere";
    // name, mismatch, the receipt's text line, its JSON members as an object
    let rows = [
        (
            "platform",
            Mismatch::Platform { recorded: "linux-x86_64".into(), current: "macos-arm64".into() },
            "ccjin: no receipt answers check search-unit on this machine: receipt 8b21d04c7e11a3f2 (failed) was made on \
             linux-x86_64, this machine is macos-arm64\n",
            r#"{"error":"no receipt answers check search-unit on this machine","receipt":"8b21d04c7e11a3f2","verdict":"failed","differs":"platform","recorded":"linux-x86_64","current":"macos-arm64"}"#,
        ),
        (
            "tool",
            Mismatch::Tool { name: "rustc".into(), recorded: "1.80.0".into(), current: Some("1.81.0".into()) },
            "ccjin: no receipt answers check search-unit on this machine: receipt 8b21d04c7e11a3f2 (failed) records rustc \
             1.80.0, this machine has 1.81.0\n",
            r#"{"error":"no receipt answers check search-unit on this machine","receipt":"8b21d04c7e11a3f2","verdict":"failed","differs":"tool","tool":"rustc","recorded":"1.80.0","current":"1.81.0"}"#,
        ),
        (
            "tool missing here",
            Mismatch::Tool { name: "rustc".into(), recorded: "1.80.0".into(), current: None },
            "ccjin: no receipt answers check search-unit on this machine: receipt 8b21d04c7e11a3f2 (failed) records rustc \
             1.80.0, this machine has none\n",
            r#"{"error":"no receipt answers check search-unit on this machine","receipt":"8b21d04c7e11a3f2","verdict":"failed","differs":"tool","tool":"rustc","recorded":"1.80.0","current":null}"#,
        ),
    ];
    for (name, mismatch, plain, members) in rows {
        let (got_plain, got_members, next) = show_unmatched("search-unit", &show_fixture(false), &mismatch);
        assert_eq!(got_plain, plain, "{name}");
        assert_eq!(json_text(&JsonValue::Obj(got_members)), members, "{name}");
        assert_eq!(next, step, "{name}");
    }
    let mismatch = Mismatch::Platform { recorded: "linux-x86_64".into(), current: "macos-arm64".into() };
    let (_, _, next) = show_unmatched("a b", &show_fixture(false), &mismatch);
    assert_eq!(next, "ccjin run 'a b', or to see it: ccjin show 'a b' --anywhere");
}
