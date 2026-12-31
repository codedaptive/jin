// codechi:test zut
use super::sole_holder::sole_holder;

#[test]
fn the_sole_holder_is_the_one_file_that_holds_every_test() {
    let mut failures = Vec::new();
    for (row, holders, expected) in [
        ("one test with a holder", &[Some("T/A.swift")][..], Some("T/A.swift")),
        ("two tests, same holder", &[Some("T/A.swift"), Some("T/A.swift")], Some("T/A.swift")),
        ("two different holders", &[Some("T/A.swift"), Some("T/B.swift")], None),
        ("one test, no known holder", &[None], None),
        ("no known holder, then a holder", &[None, Some("T/A.swift")], None),
        ("a holder, then no known holder", &[Some("T/A.swift"), None], None),
    ] {
        let tests: Vec<(String, Option<String>)> =
            holders.iter().enumerate().map(|(i, holder)| (format!("t{i}"), holder.map(String::from))).collect();
        let got = sole_holder(&tests).map(String::as_str);
        if got != expected {
            failures.push(format!("{row}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
