// codechi:test zut
use super::show_result::show_result;

#[test]
fn show_result_accepts_only_one_optional_id() {
    assert_eq!(show_result(&[]), Ok(None));
    assert_eq!(show_result(&["r1".into()]), Ok(Some("r1")));
    for (args, cause) in [
        (vec!["--gaps".into()], "show does not take --gaps."),
        (vec!["r1".into(), "r2".into()], "show does not take r2."),
        (vec!["-x".into(), "r1".into()], "show does not take -x."),
    ] {
        let error = show_result(&args).unwrap_err();
        assert!(error.contains(cause), "{args:?}: {error}");
        assert!(error.ends_with("tool fault: usage; slower path: cjin show --help"), "{error}");
    }
}
