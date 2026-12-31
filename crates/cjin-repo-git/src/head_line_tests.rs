// codechi:test zut
use super::head_line;

#[test]
fn reads_the_first_line_trimmed() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    for (lines, expected) in [
        (vec![id.to_owned()], Some(id)),
        (vec![format!("  {id}  ")], Some(id)),
        (vec![id.to_owned(), "fedcba9876543210fedcba9876543210fedcba98".to_owned()], Some(id)),
        (vec![], None),
        (vec![String::new()], None),
        (vec!["   ".to_owned()], None),
    ] {
        assert_eq!(head_line(&lines).as_deref(), expected, "{lines:?}");
    }
}
