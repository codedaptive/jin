// codechi:test zut
use super::prove_args::ProveArgs;

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|w| w.to_string()).collect()
}

#[test]
fn parse_keeps_include_ignored_and_refuses_bad_values_after_it() {
    for args in [
        &["--level", "zut", "--include-ignored"][..],
        &["--level", "zut", "--plan", "--include-ignored"],
        &["--level", "zut", "--full", "--because", "asked", "--include-ignored"],
    ] {
        let parsed = ProveArgs::parse(&words(args)).unwrap_or_else(|e| panic!("{args:?}: {e}"));
        assert!(parsed.include_ignored, "{args:?}");
    }
    assert!(!ProveArgs::parse(&words(&["--level", "zut"])).unwrap().include_ignored);
    for (args, needle) in [
        (&["--level", "zut", "--include-ignored", "--jobs", "0"][..], "--jobs takes a whole number from 1 up"),
        (&["--level", "zut", "--plan", "--include-ignored", "--within"], "--within needs a time"),
        (&["--level", "zut", "--full", "--include-ignored"], "--full needs --because"),
    ] {
        let said = ProveArgs::parse(&words(args)).err().unwrap_or_else(|| panic!("{args:?} was taken"));
        assert!(said.contains(needle), "{args:?}: {said}");
    }
}
