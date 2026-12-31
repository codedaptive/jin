// codechi:test zut
use super::env_digest_rewritten;
use ccsrv_db::persistence_kit::TypedValue::Text;
use cjin_store::UnreadKind;

#[test]
fn rewritten_values_keep_the_row_identity_out_of_feedback() {
    for variable in [Some("TARGET_VARIABLE"), None] {
        let identity = vec![Some(Text("private-value".into()))];
        let notice = env_digest_rewritten("row_hashes", identity, "owner", variable);
        assert_eq!(notice.key, [Some(Text("stored".into())), Some(Text("row_hashes".into())), Some(Text("private-value".into()))]);
        assert_eq!(notice.unread.name, "owner");
        let line = notice.unread.to_string();
        assert!(!line.contains("private-value"));
        assert!(line.contains("replaced") && line.contains("digest"));
        match variable {
            Some(_) => assert_eq!(notice.unread.kind, UnreadKind::EnvDigestRewritten { variable: "TARGET_VARIABLE".into() }),
            None => assert_eq!(notice.unread.reason, "its name cannot be read"),
        }
    }
}
