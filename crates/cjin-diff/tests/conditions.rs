use cjin_diff::*;
use cjin_rows::{Row, GROUP, WT};
#[test]
fn keys_ignore_order_and_repeats_but_include_state() {
    let a = Row::new(WT, "a", "1");
    let b = Row::new(WT, "b", "2");
    let k = registration_key(&[a.clone(), b.clone()]);
    assert_eq!(k, registration_key(&[b.clone(), a.clone(), a.clone()]));
    assert_ne!(k, registration_key(&[a, Row::new(WT, "b", "3")]));
    assert_eq!(group_row("g", &[b.clone()]).kind, GROUP);
    assert_eq!(group_row("g", &[b.clone()]).hash, registration_key(&[b]));
}
#[test]
fn diff_names_only_changed_inputs() {
    let rows = [Row::new(WT, "a", "1"), Row::new(WT, "b", "2")];
    assert_eq!(diff_rows(&rows, &|_| "1".into()), [&rows[1]]);
}
#[test]
fn group_uses_recorded_members_or_fails_closed() {
    let member = Row::new(WT, "a", "1");
    let row = Row::new(GROUP, "g", "key");
    let groups = [(("g".into(), "key".into()), vec![member.clone()])].into();
    assert_eq!(current_hash(&row, &Default::default(), &|_| "1".into()), "?");
    assert_eq!(expand_groups(&[row.clone()], &Default::default()), [row.clone()]);
    assert_eq!(expand_groups(&[row.clone()], &groups), [member.clone()]);
    assert_eq!(changed_members(&[row.clone()], &groups, &|_| "2".into()), [member.clone()]);
    assert_eq!(current_hash(&row, &groups, &|_| "1".into()), registration_key(&[member]));
}
