// codechi:test zut
use super::take_untraced;

#[test]
fn take_untraced_keeps_other_entries_and_returns_the_first_reason() {
    let mut failed = Vec::new();
    for (entries, reason, kept) in [
        (vec!["a (Protected)", "b (TracerCannotStart: first)", "c (ReadLost)", "d (TraceForbidden)"],
            Some("first"), vec!["a (Protected)", "c (ReadLost)"]),
        (vec!["a (TracerCannotStart)"], Some("the tracer did not start"), vec![]),
        (vec!["a (ReadLost)"], None, vec!["a (ReadLost)"]),
        (vec![], None, vec![]),
    ] {
        let mut unseen = entries.iter().copied().map(String::from).collect();
        if take_untraced(&mut unseen).as_deref() != reason || unseen != kept {
            failed.push(entries);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
