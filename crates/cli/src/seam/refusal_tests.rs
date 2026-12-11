use receipts::CodePart;

use super::refusal::refusal;

const NOT_CLEAN: &str = "the receipt's folder was not clean and its commit's covered code is not what ran";
const NOT_AT: &str = "the covered code at the --at commit is not what the receipt ran";

// (case, before, after, clean, at, commit code, expected reason)
type Row<'a> = (&'a str, &'a str, &'a str, Option<bool>, bool, &'a str, Option<&'a str>);

#[test]
fn refusal_says_why_a_receipt_cannot_be_reproduced() {
    let rows: &[Row] = &[
        ("at, hashes equal", "h1", "h1", Some(false), true, "h1", None),
        ("at, hash differs", "h1", "h1", Some(false), true, "h2", Some(NOT_AT)),
        ("at, clean, hash differs", "h1", "h1", Some(true), true, "h2", Some(NOT_AT)),
        ("not clean, hashes equal", "h1", "h1", Some(false), false, "h1", None),
        ("not clean, hash differs", "h1", "h1", Some(false), false, "h2", Some(NOT_CLEAN)),
        ("clean, hash differs", "h1", "h1", Some(true), false, "h2", None),
    ];
    let mut failures = Vec::new();
    for (name, before, after, clean, at, commit_code, expected) in rows {
        let code =
            CodePart { before: before.to_string(), after: after.to_string(), clean: *clean, ..CodePart::default() };
        let got = refusal(&code, *at, commit_code);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
