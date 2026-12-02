use super::find_broken;

const CARGO_LIKE: &[&str] = &["No space left on device", "failed to download"];

#[test]
fn returns_the_line_with_a_builtin_phrase() {
    let output = "   Compiling a v0.1.0\nerror: No space left on device (os error 28)\n";
    assert_eq!(
        find_broken(output, CARGO_LIKE, &[]),
        Some("error: No space left on device (os error 28)".to_string())
    );
}

#[test]
fn returns_the_line_with_an_extra_phrase() {
    let output = "running 2 tests\nfixture server refused the connection\n";
    let extra = vec!["refused the connection".to_string()];
    assert_eq!(
        find_broken(output, CARGO_LIKE, &extra),
        Some("fixture server refused the connection".to_string())
    );
}

#[test]
fn ignores_case_of_line_and_phrase() {
    let output = "ERROR: FAILED TO DOWNLOAD from `https://static.crates.io/crates/serde/1.0.210/download`\n";
    let extra = vec!["DISK QUOTA".to_string()];
    assert_eq!(
        find_broken(output, CARGO_LIKE, &extra),
        Some("ERROR: FAILED TO DOWNLOAD from `https://static.crates.io/crates/serde/1.0.210/download`".to_string())
    );
    assert_eq!(
        find_broken("error: disk quota exceeded\n", &[], &extra),
        Some("error: disk quota exceeded".to_string())
    );
}

#[test]
fn the_first_matching_line_in_output_order_wins() {
    let output = "    error: failed to download from `https://static.crates.io/crates/serde/1.0.210/download`\nNo space left on device\n";
    assert_eq!(
        find_broken(output, CARGO_LIKE, &[]),
        Some("error: failed to download from `https://static.crates.io/crates/serde/1.0.210/download`".to_string())
    );
}

#[test]
fn the_line_comes_back_trimmed_and_without_colour() {
    let output = "  \x1b[1;31merror\x1b[0m: No space left on device  \n";
    assert_eq!(
        find_broken(output, CARGO_LIKE, &[]),
        Some("error: No space left on device".to_string())
    );
}

#[test]
fn a_phrase_split_by_colour_still_matches() {
    let output = "No space \x1b[1mleft\x1b[0m on device\n";
    assert_eq!(find_broken(output, CARGO_LIKE, &[]), Some("No space left on device".to_string()));
}

#[test]
fn empty_phrases_match_nothing() {
    let output = "running 1 test\ntest a ... ok\n";
    assert_eq!(find_broken(output, &[""], &[String::new()]), None);
}

#[test]
fn none_when_no_phrase_is_in_the_output() {
    let output = "running 1 test\ntest a ... FAILED\n";
    assert_eq!(find_broken(output, CARGO_LIKE, &["refused".to_string()]), None);
}

#[test]
fn none_for_empty_output() {
    assert_eq!(find_broken("", CARGO_LIKE, &[]), None);
}
