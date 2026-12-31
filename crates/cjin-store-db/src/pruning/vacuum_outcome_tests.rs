// codechi:test zut
use super::vacuum_outcome;
use ccsrv_db::DbError;

#[test]
fn vacuum_outcome_reports_success_or_error() {
    for (name, input, expected) in [
        ("ok", Ok(()), (true, None)),
        (
            "backend",
            Err(DbError::Backend("cannot VACUUM - SQL statements in progress".into())),
            (false, Some("database error: cannot VACUUM - SQL statements in progress".to_string())),
        ),
        (
            "busy",
            Err(DbError::Busy("wal_checkpoint".into())),
            (false, Some("the database stayed busy for 30 seconds (wal_checkpoint)".to_string())),
        ),
    ] {
        assert_eq!(vacuum_outcome(input), expected, "{name}");
    }
}
