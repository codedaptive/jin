// codechi:test zut
use super::super::Unusable;
use super::OpenError::*;
use crate::SetAside;

#[test]
fn display() {
    for (error, expected, reason) in [
        (Missing("proof.db".into()), "no database at proof.db", None),
        (UpgradeRequired("/state/abc.2.db".into()),
         "/state/abc.2.db was written by an earlier Jin, which this Jin cannot open; nothing in it was changed. Its results are not needed: move it aside and run the same command to start a fresh store", None),
        (Newer { path: "proof.db".into(), found: 8, ours: 7 },
         "store unusable for this call: the database proof.db has schema 8, newer than this program's 7; install the newer program",
         Some("the database proof.db has schema 8, newer than this program's 7; install the newer program")),
        (Older { path: "proof.db".into(), found: 6, ours: 7 },
         "the database proof.db has schema 6, older than this program's 7; run a command that writes first", None),
        (NotLocal { path: "proof.db".into(), file_system: "network".into() },
         "store unusable for this call: proof.db is on a network file system; keep the database on a local disk",
         Some("proof.db is on a network file system; keep the database on a local disk")),
        (NotThisRepository { path: "proof.db".into(), recorded: "abc123".into(), asked: "def456".into() },
         "the database proof.db records the repository abc123, not def456", None),
        (Busy("locked".into()), "store unusable for this call: the database stayed busy for 30 seconds (locked)",
         Some("the database stayed busy for 30 seconds (locked)")),
        (Unreadable("broken".into()), "store unusable for this call: database error: broken", Some("database error: broken")),
    ] {
        assert_eq!(Unusable::of(&error.to_string()).map(|u| u.reason).as_deref(), reason);
        assert_eq!(error.to_string(), expected);
        assert_eq!(String::from(error), expected);
    }
}

#[test]
fn set_aside() {
    let paths = SetAside { old: "proof.db".into(), new: "proof.2.db".into() };
    for (error, expected) in [
        (Unreadable("broken".into()), None),
        (AfterSetAside { set_aside: paths.clone(), error: Box::new(Unreadable("broken".into())) }, Some(&paths)),
    ] {
        assert_eq!(error.set_aside(), expected);
        assert!(error.unread_calls().is_empty());
        assert_eq!(error.to_string(), "store unusable for this call: database error: broken");
        assert_eq!(Unusable::of(&error.to_string()).unwrap().reason, "database error: broken");
    }
}
