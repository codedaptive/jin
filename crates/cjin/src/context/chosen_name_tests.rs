use super::chosen_name;
use cjin_store::OpenError;
use std::cell::RefCell;

#[test]
fn chooses_a_name_from_the_store_answer() {
    let cases = [
        (
            "short name opens",
            "abc123def456",
            "abc123def4567890abcdef1234567890abcdef12",
            Ok(()),
            "abc123def456",
            Some("abc123def456"),
        ),
        (
            "short name belongs to another repository",
            "abc123def456",
            "abc123def4567890abcdef1234567890abcdef12",
            Err(OpenError::NotThisRepository {
                path: "abc123def456.db".into(),
                recorded: "fedcba9876543210fedcba9876543210fedcba98".into(),
                asked: "abc123def4567890abcdef1234567890abcdef12".into(),
            }),
            "abc123def4567890abcdef1234567890abcdef12",
            Some("abc123def456"),
        ),
        (
            "short name is missing",
            "abc123def456",
            "abc123def4567890abcdef1234567890abcdef12",
            Err(OpenError::Missing("abc123def456.db".into())),
            "abc123def456",
            Some("abc123def456"),
        ),
        (
            "short name is busy",
            "abc123def456",
            "abc123def4567890abcdef1234567890abcdef12",
            Err(OpenError::Busy("x".into())),
            "abc123def456",
            Some("abc123def456"),
        ),
        (
            "full name needs no check",
            "abc123def4567890abcdef1234567890abcdef12",
            "abc123def4567890abcdef1234567890abcdef12",
            Ok(()),
            "abc123def4567890abcdef1234567890abcdef12",
            None,
        ),
    ];

    for (label, short, full, answer, expected, expected_asked) in cases {
        let asked = RefCell::new(None);
        let result = chosen_name(short, full, |name| {
            *asked.borrow_mut() = Some(name.to_owned());
            answer
        });
        assert_eq!(result, expected, "{label}: chosen name");
        assert_eq!(asked.borrow().as_deref(), expected_asked, "{label}: checked name");
    }
}
