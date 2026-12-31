// codechi:test zut
use super::env_block_notices;
use ccsrv_db::persistence_kit::TypedValue::{Int, Text};
use cjin_rows::Row;
use cjin_store::UnreadKind;

fn replaced(variable: &str) -> UnreadKind {
    UnreadKind::EnvDigestRewritten { variable: variable.into() }
}

#[test]
fn env_rows_are_named_by_block_and_position_and_a_written_absence_only_when_normalized() {
    let rows = [
        Row::new("env", "A", "raw-a"),
        Row::new("file", "source", "-"),
        Row::new("env", "B", "-"),
        Row::new("env", "A", "raw-a"),
        Row::new("env", "C", "raw-c"),
    ];
    let unset = UnreadKind::StoredRecord { meaning: "its absent value is normalized to unset." };
    for (block, normalize_absent, expected) in [
        (&rows[..], true, vec![(0, replaced("A")), (2, unset.clone()), (3, replaced("A")), (4, replaced("C"))]),
        (&rows[..], false, vec![(0, replaced("A")), (3, replaced("A")), (4, replaced("C"))]),
        (&rows[1..2], true, vec![]),
        (&rows[2..3], true, vec![(0, unset.clone())]),
        (&rows[2..3], false, vec![]),
    ] {
        let mut notices = Vec::new();
        env_block_notices("input_blocks", &[Some(Int(17))], "input block 17", block, normalize_absent, &mut notices);
        assert_eq!(notices.len(), expected.len());
        for (notice, (position, kind)) in notices.iter().zip(expected) {
            assert_eq!(notice.key, [Some(Text("stored".into())), Some(Text("input_blocks".into())), Some(Int(17)), Some(Int(position))]);
            assert_eq!(notice.unread.name, "input block 17");
            assert_eq!(notice.unread.kind, kind);
            assert!(!notice.unread.to_string().contains("raw-"));
        }
    }
}

#[test]
fn a_normalized_absence_gives_only_the_escaped_variable_as_its_reason() {
    for (name, reason) in [("B", "B"), ("A; B", "A\\u{3b} B"), ("A\nB", "A\\nB")] {
        let mut notices = Vec::new();
        let rows = [Row::new("env", name, "-")];
        env_block_notices("crate_builds", &[Some(Text("unit".into()))], "build-owner", &rows, true, &mut notices);
        assert_eq!(notices.len(), 1, "{reason}");
        assert_eq!(notices[0].unread.name, "build-owner", "{reason}");
        assert_eq!(notices[0].unread.reason, reason);
    }
}
