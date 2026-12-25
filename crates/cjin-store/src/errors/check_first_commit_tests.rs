// codechi:test zut
use super::super::OpenError::NotThisRepository;
use super::check_first_commit;
use std::path::Path;

#[test]
fn only_a_short_name_with_another_id_is_refused() {
    for (case, name, recorded, expected) in [
        ("full name, another id", "abc123def456", Some("abc123999999"), Ok(None)),
        ("short name, same id", "abc123", Some("abc123def456"), Ok(None)),
        ("short name, none recorded", "abc123", None, Ok(Some("abc123def456".to_string()))),
        ("short name, another id", "abc123", Some("abc123999999"), Err(NotThisRepository {
            path: "abc123/proof.db".into(), recorded: "abc123999999".into(), asked: "abc123def456".into(),
        })),
        ("full name, none recorded", "abc123def456", None, Ok(Some("abc123def456".to_string()))),
    ] {
        assert_eq!(check_first_commit(Path::new("abc123/proof.db"), name, "abc123def456", recorded), expected, "{case}");
    }
}
