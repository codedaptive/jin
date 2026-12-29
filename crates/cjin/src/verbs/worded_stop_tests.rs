// codechi:test zut

#[test]
fn no_kept_status_preserves_raw_text() {
    assert_eq!(super::worded_stop::worded_stop("stop\t\n".into(), None), "stop\t\n");
}
