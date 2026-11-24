use crate::parse_revision_count::parse_revision_count;
use crate::VcsError;

#[test]
fn decimal_counts_are_trimmed_and_parsed() {
    assert_eq!(parse_revision_count("3\n"), Ok(3));
    assert_eq!(parse_revision_count("0"), Ok(0));
    assert_eq!(parse_revision_count("  18446744073709551615\n"), Ok(u64::MAX));
}

#[test]
fn blank_count_is_failed() {
    for text in ["", " \t\n"] {
        assert!(matches!(parse_revision_count(text), Err(VcsError::Failed(_))), "{text:?}");
    }
}

#[test]
fn non_ascii_digits_and_other_characters_are_failed() {
    for text in ["-1", "+3", "3 4", "1e3", "x", "٣"] {
        assert!(matches!(parse_revision_count(text), Err(VcsError::Failed(_))), "{text:?}");
    }
}

#[test]
fn count_above_u64_max_is_failed() {
    assert!(matches!(parse_revision_count("18446744073709551616"), Err(VcsError::Failed(_))));
}
