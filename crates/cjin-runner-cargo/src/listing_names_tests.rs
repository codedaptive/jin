// codechi:test zut
use super::listing_names::listing_names;

#[test]
fn listing_names_validates_both_listings() {
    let binary = "target/debug/deps/suite-abc";
    for (case, ordinary, ignored, expected) in [
        (
            "drop benchmarks",
            "z::one: test\nspeed: benchmark\na: test\n",
            "speed: benchmark\n",
            Ok(vec![("z::one".to_owned(), false), ("a".to_owned(), false)]),
        ),
        (
            "ignored in both",
            "skip: test\nrun: test\n",
            "skip: test\n",
            Ok(vec![("skip".to_owned(), true), ("run".to_owned(), false)]),
        ),
        (
            "ignored only",
            "run: test\n",
            "z: test\na: test\n",
            Ok(vec![("run".to_owned(), false), ("z".to_owned(), true), ("a".to_owned(), true)]),
        ),
        ("empty", "", "", Ok(vec![])),
        (
            "other line",
            "run: test\nrunning 1 test\n",
            "",
            Err(("--list", "running 1 test")),
        ),
        ("empty name", "", ": test\n", Err(("--list --ignored", ": test"))),
        (
            "repeated name, two kinds",
            "same: test\nsame: benchmark\n",
            "",
            Err(("--list", "same: benchmark")),
        ),
        (
            "repeated name, one kind",
            "",
            "a: test\na: test\n",
            Err(("--list --ignored", "a: test")),
        ),
        (
            "different kinds",
            "other: benchmark\n",
            "other: test\n",
            Err(("--list --ignored", "other: test")),
        ),
    ] {
        let actual = listing_names(binary, ordinary, ignored);
        match expected {
            Ok(names) => assert_eq!(actual, Ok(names), "{case}"),
            Err((label, line)) => {
                let message = actual.expect_err(case);
                assert_eq!(message.matches(binary).count(), 1, "{case}: {message}");
                assert!(message.contains(label), "{case}: {message}");
                assert_eq!(message.contains("--ignored"), label == "--list --ignored", "{case}: {message}");
                assert!(message.contains(&format!("\"{line}\"")), "{case}: {message}");
                let listing = if label == "--list" { ordinary } else { ignored };
                assert!(message.ends_with(&format!("\n{listing}")), "{case}: {message}");
            }
        }
    }
    let long: String = (0..50).map(|i| format!("t{i:02}: test\n")).chain(["bad line\n".to_owned()]).collect();
    let message = listing_names(binary, &long, "").expect_err("long listing");
    assert!(message.contains("\n1 earlier lines (10 bytes) not shown\nt01: test\n"), "{message}");
    assert!(message.ends_with("t49: test\nbad line\n"), "{message}");
    assert!(!message.contains("t00: test"), "{message}");
}
