// codechi:test zut
use super::super::OpenError::NotThisRepository;
use super::check_first_commit;
use crate::FirstCommit;
use std::path::Path;

#[test]
fn only_a_short_name_with_another_id_is_refused() {
    let mut failed = Vec::new();
    for (case, name, asked, recorded, expected) in [
        ("short name, unreadable, asked is the sentinel text", "abc123", "one Jin cannot read", FirstCommit::Unreadable("its first commit cannot be read".into()), Err(NotThisRepository {
            path: "abc123/proof.db".into(), recorded: "Jin cannot identify (its first commit cannot be read)".into(), asked: "one Jin cannot read".into(),
        })),
        ("full name, another id", "abc123def456", "abc123def456", FirstCommit::Id("abc123999999".into()), Ok(None)),
        ("short name, same id", "abc123", "abc123def456", FirstCommit::Id("abc123def456".into()), Ok(None)),
        ("short name, none recorded", "abc123", "abc123def456", FirstCommit::None, Ok(Some("abc123def456".to_string()))),
        ("short name, another id", "abc123", "abc123def456", FirstCommit::Id("abc123999999".into()), Err(NotThisRepository {
            path: "abc123/proof.db".into(), recorded: "abc123999999".into(), asked: "abc123def456".into(),
        })),
        ("full name, none recorded", "abc123def456", "abc123def456", FirstCommit::None, Ok(Some("abc123def456".to_string()))),
        ("short name, unreadable", "abc123", "abc123def456", FirstCommit::Unreadable("its first commit cannot be read".into()), Err(NotThisRepository {
            path: "abc123/proof.db".into(), recorded: "Jin cannot identify (its first commit cannot be read)".into(), asked: "abc123def456".into(),
        })),
        ("full name, unreadable", "abc123def456", "abc123def456", FirstCommit::Unreadable("its first commit cannot be read".into()), Ok(None)),
    ] {
        let result = std::panic::catch_unwind(|| {
            assert_eq!(check_first_commit(Path::new("abc123/proof.db"), name, asked, &recorded), expected, "{case}");
        });
        if result.is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
