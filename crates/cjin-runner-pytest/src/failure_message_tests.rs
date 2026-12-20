// codechi:test zut
use super::{failure_message, Failed, Uncollected};

#[test]
fn failure_message_preserves_listing_errors_and_partial_collections() {
    let file = Uncollected { path: "test_bad.py".into(), output: "import failed".into() };
    for (case, reports, session, allow, expected) in [
        ("exit", Err(Failed::Exit), Ok(()), false, Err("Listing sample failed (exit 1):\nfirst\nlast".into())),
        ("incomplete", Err(Failed::Incomplete), Ok(()), false, Err("incomplete pytest listing for sample.".into())),
        ("session", Ok(vec![]), Err("invalid reads".into()), true, Err("invalid reads".into())),
        ("complete", Ok(vec![]), Ok(()), false, Ok(vec![])),
        ("partial", Ok(vec![file.clone()]), Ok(()), true, Ok(vec![file.clone()])),
        ("uncollected", Ok(vec![file]), Ok(()), false,
            Err("Listing sample: pytest could not collect test_bad.py:\nimport failed".into())),
    ] {
        assert_eq!(failure_message("sample", "exit 1", "first\nlast\n", reports, &session, allow), expected, "{case}");
    }
}
