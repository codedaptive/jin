use super::check_folder_name;

enum Expect<'a> {
    Kept,
    Safe,
    Is(&'a str),
    Differs(&'a str),
}

fn is_safe(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-'))
}

/// Ends in `-` followed by exactly 16 lowercase hex digits.
fn is_hashed(name: &str) -> bool {
    let (rest, hash) = name.split_at(name.len().saturating_sub(16));
    rest.ends_with('-') && hash.len() == 16 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[test]
fn check_folder_name_is_safe_short_stable_and_distinct() {
    let long = "x".repeat(300);
    let long_a = format!("{}a", "y".repeat(299));
    let long_b = format!("{}b", "y".repeat(299));
    let rows: Vec<(&str, Expect)> = vec![
        ("unit", Expect::Kept),
        ("demo", Expect::Kept),
        ("speed", Expect::Kept),
        ("accept", Expect::Kept),
        (&long, Expect::Safe),
        ("a/b", Expect::Safe),
        ("a\\b", Expect::Safe),
        ("a:b", Expect::Safe),
        ("a*b", Expect::Safe),
        ("a?b", Expect::Safe),
        ("a\"b", Expect::Safe),
        ("a<b", Expect::Safe),
        ("a>b", Expect::Safe),
        ("a|b", Expect::Safe),
        ("a\u{1}b", Expect::Safe),
        ("ab ", Expect::Differs("ab")),
        ("ab.", Expect::Safe),
        ("CON", Expect::Safe),
        ("nul", Expect::Safe),
        ("com1.txt", Expect::Safe),
        ("abc-0123456789abcdef", Expect::Safe),
        ("Unit", Expect::Differs("unit")),
        (&long_a, Expect::Differs(&long_b)),
        ("cargo test", Expect::Is("cargo-test-0031fd18feb55b6b")),
    ];
    for (id, expect) in rows {
        let name = check_folder_name(id);
        assert_eq!(name, check_folder_name(id), "{id:?}: not stable");
        match expect {
            Expect::Kept => assert_eq!(name, id),
            Expect::Safe => assert!(is_safe(&name) && is_hashed(&name), "{id:?} gave {name:?}"),
            Expect::Is(want) => assert_eq!(name, want),
            Expect::Differs(other) => {
                assert!(is_safe(&name), "{id:?} gave {name:?}");
                assert_ne!(name, check_folder_name(other), "{id:?}");
            }
        }
    }
}
