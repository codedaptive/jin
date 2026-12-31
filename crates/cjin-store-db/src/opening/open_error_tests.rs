use super::open_error::open_error;
use ccsrv_db::DbError;
use cjin_store::OpenError;

#[test]
fn unreadable_names_the_cause_without_the_path_or_reason() {
    let encryption_off = |detail: &str| DbError::EncryptionOff { path: detail.into(), why: detail.into() };
    for (first, second, cause) in [
        (DbError::KeyBackup("private".into()), DbError::KeyBackup("other".into()), "key backup"),
        (encryption_off("private"), encryption_off("other"), "encryption off"),
    ] {
        let mapped = open_error(first);
        assert_eq!(mapped, open_error(second), "{cause}");
        assert!(matches!(mapped, OpenError::Unreadable(why) if why.contains(cause)), "{cause}");
    }
}
