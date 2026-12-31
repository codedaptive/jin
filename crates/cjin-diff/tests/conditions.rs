// codechi:test zut
use cjin_diff::*;
use cjin_rows::{registration_key, Row, GROUP, WT};
#[test]
fn diff_names_only_changed_inputs() {
    let rows = [Row::new(WT, "a", "1"), Row::new(WT, "b", "2")];
    assert_eq!(diff_rows(&rows, &|_| "1".into()), [&rows[1]]);
    for (hash, changed) in [("unchecked", true), ("unreadable:3:1", true), ("abc123", false)] {
        let row = Row::new(WT, "input", hash);
        let found = diff_rows(std::slice::from_ref(&row), &|_| hash.into());
        assert_eq!(!found.is_empty(), changed, "hash={hash}");
        if changed {
            assert_eq!(found, [&row], "hash={hash}");
        }
    }
}
#[test]
fn group_uses_recorded_members_or_fails_closed() {
    let member = Row::new(WT, "a", "1");
    let row = Row::new(GROUP, "g", "key");
    let groups = [(("g".into(), "key".into()), vec![member.clone()])].into();
    assert_eq!(current_hash(&row, &Default::default(), &|_| "1".into()), "?");
    assert_eq!(expand_groups(&[row.clone()], &Default::default()), [row.clone()]);
    assert_eq!(expand_groups(&[row.clone()], &groups), [member.clone()]);
    assert_eq!(current_hash(&row, &groups, &|_| "1".into()), registration_key(&[member]));
}
