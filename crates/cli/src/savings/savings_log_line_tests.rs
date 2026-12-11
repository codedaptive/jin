use super::savings_log_line;

#[test]
fn writes_the_exact_line_with_the_folders_escaped() {
    assert_eq!(
        savings_log_line(86400, Some("/tmp/x \"q\""), "/tmp/x \"q\"/sub", 12, 3456),
        r#"{"time":"1970-01-02T00:00:00Z","top":"/tmp/x \"q\"","folder":"/tmp/x \"q\"/sub","verb":"run","output_tokens":12,"baseline_tokens":3456}"#
    );
}

#[test]
fn time_is_the_utc_second_given_and_an_unknown_top_is_null() {
    assert_eq!(
        savings_log_line(1_700_000_000, None, "/r", 0, 0),
        r#"{"time":"2023-11-14T22:13:20Z","top":null,"folder":"/r","verb":"run","output_tokens":0,"baseline_tokens":0}"#
    );
}
