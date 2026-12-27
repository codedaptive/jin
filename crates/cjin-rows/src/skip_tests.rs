// codechi:test zut
use super::skip;

#[test]
fn judges_whole_output_by_runner_kind() {
    let why = "the runner did not run exactly one test: 1 skipped";
    let head = format!("{why}\n{}", "x".repeat(crate::CUT_SIDE - why.len() - 1));
    let cut = format!("{head}{}{}", crate::cut_marker(5), "y".repeat(crate::CUT_SIDE));
    let swift = "the test was skipped when run, so it proves nothing";
    for (name, kind, text, expected) in [
        ("cut output", Some("pytest"), cut.as_str(), true),
        ("swift under cargo", Some("cargo"), swift, false),
        ("swift under swift", Some("swift"), swift, true),
    ] {
        assert_eq!(skip(kind, "error", "rs:pkg/test/target::m::t", || Ok::<_, std::convert::Infallible>([text])), Ok(expected), "{name}");
    }
}
