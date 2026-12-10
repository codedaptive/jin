use super::find_broken;
use crate::text::RunLog;

const CARGO_LIKE: &[&str] = &["failed to select a version for", "failed to download"];

#[test]
fn returns_the_line_with_a_builtin_phrase() {
    let output = "   Compiling a v0.1.0\nerror: failed to select a version for `serde`.\n";
    assert_eq!(
        find_broken(RunLog::text(output).plain_lines(), CARGO_LIKE, &[]),
        Some("error: failed to select a version for `serde`.".to_string())
    );
}

#[test]
fn returns_the_line_with_an_extra_phrase() {
    let output = "running 2 tests\nfixture server refused the connection\n";
    let extra = vec!["refused the connection".to_string()];
    assert_eq!(
        find_broken(RunLog::text(output).plain_lines(), CARGO_LIKE, &extra),
        Some("fixture server refused the connection".to_string())
    );
}

#[test]
fn ignores_case_of_line_and_phrase() {
    let output = "ERROR: FAILED TO DOWNLOAD from `https://static.crates.io/crates/serde/1.0.210/download`\n";
    let extra = vec!["REGISTRY UNREACHABLE".to_string()];
    assert_eq!(
        find_broken(RunLog::text(output).plain_lines(), CARGO_LIKE, &extra),
        Some("ERROR: FAILED TO DOWNLOAD from `https://static.crates.io/crates/serde/1.0.210/download`".to_string())
    );
    assert_eq!(
        find_broken(RunLog::text("error: registry unreachable\n").plain_lines(), &[], &extra),
        Some("error: registry unreachable".to_string())
    );
}

#[test]
fn the_first_matching_line_in_output_order_wins() {
    let output = "    error: failed to download from `https://static.crates.io/crates/serde/1.0.210/download`\nerror: failed to select a version for `serde`.\n";
    assert_eq!(
        find_broken(RunLog::text(output).plain_lines(), CARGO_LIKE, &[]),
        Some("error: failed to download from `https://static.crates.io/crates/serde/1.0.210/download`".to_string())
    );
}

#[test]
fn the_line_comes_back_trimmed() {
    let output = "  error: failed to select a version for `serde`.  \n";
    assert_eq!(
        find_broken(RunLog::text(output).plain_lines(), CARGO_LIKE, &[]),
        Some("error: failed to select a version for `serde`.".to_string())
    );
}

#[test]
fn a_phrase_is_matched_against_the_trimmed_line() {
    // (case, output, broken_when phrase, the broken reason)
    let rows: [(&str, &str, &str, Option<&str>); 3] = [
        ("a leading space does not match indentation", "    refused here\n", " refused", None),
        ("a trailing space does not match a line's trailing space", "it refused \n", "refused ", None),
        ("a leading space matches inside the line", "  server refused it\n", " refused", Some("server refused it")),
    ];
    for (case, output, phrase, want) in rows {
        let found = find_broken(RunLog::text(output).plain_lines(), &[], &[phrase.to_string()]);
        assert_eq!(found.as_deref(), want, "{case}");
    }
}

#[test]
fn each_full_disk_line_breaks_a_run_with_no_phrases_given() {
    // (case, output, the broken reason)
    let rows: [(&str, &str, Option<&str>); 6] = [
        (
            "no space left",
            "  error: failed to write target/x: No space left on device (os error 28)\n",
            Some("error: failed to write target/x: No space left on device (os error 28)"),
        ),
        (
            "not enough space on Windows",
            "Error: There is not enough space on the disk. (os error 112)\n",
            Some("Error: There is not enough space on the disk. (os error 112)"),
        ),
        (
            "disk quota",
            "OSError: [Errno 122] Disk quota exceeded\n",
            Some("OSError: [Errno 122] Disk quota exceeded"),
        ),
        ("disc quota on macOS", "write /tmp/x: disc quota exceeded\n", Some("write /tmp/x: disc quota exceeded")),
        (
            "storage quota on Windows",
            "Error: The requested file operation failed because the storage quota was exceeded. (os error 1295)\n",
            Some("Error: The requested file operation failed because the storage quota was exceeded. (os error 1295)"),
        ),
        ("out of memory is not a full disk", "fork: Cannot allocate memory\n", None),
    ];
    for (case, output, want) in rows {
        assert_eq!(find_broken(RunLog::text(output).plain_lines(), &[], &[]).as_deref(), want, "{case}");
    }
}

#[test]
fn empty_phrases_match_nothing() {
    let output = "running 1 test\ntest a ... ok\n";
    assert_eq!(find_broken(RunLog::text(output).plain_lines(), &[""], &[String::new()]), None);
}

#[test]
fn none_when_no_phrase_is_in_the_output() {
    let output = "running 1 test\ntest a ... FAILED\n";
    assert_eq!(find_broken(RunLog::text(output).plain_lines(), CARGO_LIKE, &["refused".to_string()]), None);
}

#[test]
fn none_for_empty_output() {
    assert_eq!(find_broken(RunLog::text("").plain_lines(), CARGO_LIKE, &[]), None);
}
