use super::OpenError::*;

#[test]
fn display() {
    for (error, expected) in [
        (Missing("proof.db".into()), "no database at proof.db"),
        (Newer { path: "proof.db".into(), found: 8, ours: 7 },
         "the database proof.db has schema 8, newer than this program's 7; install the newer program"),
        (Older { path: "proof.db".into(), found: 6, ours: 7 },
         "the database proof.db has schema 6, older than this program's 7; run a command that writes first"),
        (NotLocal { path: "proof.db".into(), file_system: "network".into() },
         "proof.db is on a network file system; keep the database on a local disk"),
        (Busy("locked".into()), "the database stayed busy for 30 seconds (locked)"),
        (Unreadable("broken".into()), "database error: broken"),
    ] {
        assert_eq!(error.to_string(), expected);
        assert_eq!(String::from(error), expected);
    }
}
