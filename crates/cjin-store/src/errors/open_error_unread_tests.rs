// codechi:test zut
use super::OpenError::*;
use crate::{SetAside, Unread, UnreadKind};

#[test]
fn unread_calls() {
    let notices = ["SECRET_B", "SECRET_A"].map(|variable| Unread {
        kind: UnreadKind::EnvDigestRewritten { variable: variable.into() },
        name: "receipt".into(),
        reason: "its value is replaced by its digest.".into(),
    });
    let paths = SetAside { old: "proof.db".into(), new: "proof.2.db".into() };
    for (error, expected, message) in [
        (Unreadable("vacuum failed".into()), None, "store unusable for this call: database error: vacuum failed"),
        (AfterSetAside { set_aside: paths.clone(), error: Box::new(Missing("proof.2.db".into())) },
         Some(&paths), "no database at proof.2.db"),
    ] {
        let failure = WithUnread { unread: notices.to_vec(), error: Box::new(error) };
        assert_eq!(failure.unread_calls(), notices);
        assert_eq!(failure.set_aside(), expected);
        assert_eq!(failure.to_string(), message);
    }
}
