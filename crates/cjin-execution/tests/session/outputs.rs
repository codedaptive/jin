use super::*;

#[test]
fn a_created_name_cannot_hide_a_tracked_replacement_or_a_sibling_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    for changed in ["scratch", "neighbor"] {
        let mut trace = report();
        trace.reads.insert(top.join("scratch"));
        trace.created = trace.reads.clone();
        let events = (["scratch".into(), "neighbor".into()].into(), false);
        let error = run(&top, trace, &[changed], events, |_, _| {});
        assert!(pending(error, false, true).contains(&format!("{changed} changed while")));
    }
}

#[test]
fn creation_cannot_hide_another_change_in_the_same_listing() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("dir/scratch"));
    trace.created = trace.reads.clone();
    let events = (["dir/scratch".into(), "dir/other".into()].into(), false);
    let error = run(&top, trace, &[], events, |_, cmd| cmd.rows.push(Row::new(LIST, "dir", "old")));
    assert!(pending(error, false, true).contains("dir changed while"));
}
