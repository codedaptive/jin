use super::Ran;

fn ran(code: Option<i32>, stdout: &str, stderr: &str) -> Ran {
    Ran { code, stdout: stdout.to_string(), stderr: stderr.to_string() }
}

#[test]
fn shown_names_the_exit_code_and_both_streams() {
    assert_eq!(ran(Some(3), "out", "err").shown(), "exit 3, stdout: out, stderr: err");
}

#[test]
fn shown_says_killed_when_there_is_no_code() {
    assert!(ran(None, "", "").shown().starts_with("killed or timed out,"));
}

#[test]
fn shown_keeps_the_first_300_chars_of_a_stream() {
    let shown = ran(Some(0), &"a".repeat(500), "").shown();
    assert!(shown.contains(&"a".repeat(300)));
    assert!(!shown.contains(&"a".repeat(301)));
}
