use super::savings_log_line;

#[test]
fn writes_the_exact_line_with_the_folder_escaped() {
    assert_eq!(
        savings_log_line(86400, "/tmp/x \"q\"", 12, 3456),
        r#"{"time":"1970-01-02T00:00:00Z","folder":"/tmp/x \"q\"","verb":"run","output_tokens":12,"baseline_tokens":3456}"#
    );
}

#[test]
fn time_is_the_utc_second_given() {
    assert_eq!(
        savings_log_line(1_700_000_000, "/r", 0, 0),
        r#"{"time":"2023-11-14T22:13:20Z","folder":"/r","verb":"run","output_tokens":0,"baseline_tokens":0}"#
    );
}
