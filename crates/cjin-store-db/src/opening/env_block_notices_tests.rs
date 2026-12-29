// codechi:test zut
use super::env_block_notices;
use ccsrv_db::persistence_kit::TypedValue::{Int, Text};
use cjin_rows::Row;
use cjin_store::UnreadKind;

#[test]
fn repeated_variables_are_named_by_block_and_position_without_naming_absences() {
    let rows = [
        Row::new("env", "A", "raw-a"),
        Row::new("file", "source", "content"),
        Row::new("env", "B", "-"),
        Row::new("env", "A", "raw-a"),
        Row::new("env", "C", "raw-c"),
    ];
    for (block, has_env, expected) in [
        (&rows[..], true, &[(0, "A"), (3, "A"), (4, "C")][..]),
        (&rows[1..2], false, &[]),
        (&rows[2..3], true, &[]),
    ] {
        let mut notices = Vec::new();
        assert_eq!(env_block_notices("input_blocks", &[Some(Int(17))], "input block 17", block, &mut notices), has_env);
        assert_eq!(notices.len(), expected.len());
        for (notice, &(position, variable)) in notices.iter().zip(expected) {
            assert_eq!(notice.key, [Some(Text("stored".into())), Some(Text("input_blocks".into())), Some(Int(17)), Some(Int(position))]);
            assert_eq!(notice.unread.name, "input block 17");
            assert_eq!(notice.unread.kind, UnreadKind::EnvDigestRewritten { variable: variable.into() });
            assert!(!notice.unread.to_string().contains("raw-"));
        }
    }
}
