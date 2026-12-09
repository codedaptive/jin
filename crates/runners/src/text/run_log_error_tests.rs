use super::RunLog;

#[test]
fn a_log_given_as_text_has_no_error() {
    let log = RunLog::text("a\nb\n");
    assert_eq!(log.lines().count(), 2);
    assert_eq!(log.error(), None);
}
