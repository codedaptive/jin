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
    let mut failures = Vec::new();
    for (args, needle) in [
        (&["--level", "zut", "--include-ignored", "--jobs", "0"][..], "--jobs takes a whole number from 1 up"),
        (&["--level", "zut", "--plan", "--include-ignored", "--within"], "--within needs a time"),
        (&["--level", "zut", "--full", "--include-ignored"], "--full needs --because"),
        (&["--level", "zut", "--within", "9999999999999999999h"], "--within takes a time such as 150s, 10m or 1h30m, not 9999999999999999999h."),
        (&["--level", "zut", "--within", "18446744073709551615s18446744073709551615s"], "--within takes a time such as 150s, 10m or 1h30m, not 18446744073709551615s18446744073709551615s."),
    ] {
        match std::panic::catch_unwind(|| ProveArgs::parse(&words(args))) {
            Ok(Err(said)) if said.contains(needle) => (),
            Ok(Err(said)) => failures.push(format!("{args:?}: {said}")),
            Ok(Ok(_)) => failures.push(format!("{args:?} was taken")),
            Err(_) => failures.push(format!("{args:?} panicked")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
