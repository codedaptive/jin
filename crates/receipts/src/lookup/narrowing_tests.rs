use super::Narrowing;

#[test]
fn its_default_leaves_here_max_age_and_build_unset_and_struct_update_keeps_what_is_set() {
    let rows = [
        ("default", Narrowing::default(), None),
        ("max age set", Narrowing { max_age_ms: Some(5), ..Default::default() }, Some(5)),
    ];
    for (row, narrowing, max_age_ms) in rows {
        assert!(narrowing.here.is_none(), "{row}: here");
        assert_eq!(narrowing.max_age_ms, max_age_ms, "{row}: max_age_ms");
        assert_eq!(narrowing.build, None, "{row}: build");
        assert!(!narrowing.require_signature, "{row}: require_signature");
    }
}
