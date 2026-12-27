// codechi:test zut
mod take_untraced {
    #[test]
    fn take_untraced_keeps_other_entries_and_returns_each_program_and_cause_once() {
        let mut failed = Vec::new();
        for (entries, causes, kept) in [
            (vec!["a (Protected)", "b (TracerCannotStart: first)", "c (ReadLost)", "d (TraceForbidden)"],
                vec![("b", "first")], vec!["a (Protected)", "c (ReadLost)", "d (TraceForbidden)"]),
            (vec!["a (TracerCannotStart: first)", "b (ReadLost)", "c (TracerCannotStart: second)"],
                vec![("a", "first"), ("c", "second")], vec!["b (ReadLost)"]),
            (vec!["a (TracerCannotStart: first)", "b (TracerCannotStart: first)"], vec![("a", "first"), ("b", "first")], vec![]),
            (vec!["a (TracerCannotStart: first)", "a (TracerCannotStart: first)"], vec![("a", "first")], vec![]),
            (vec!["a (TracerCannotStart)"], vec![("a", "the tracer did not start")], vec![]),
            (vec!["/x/my tool (copy) (TracerCannotStart: no scratch)"], vec![("/x/my tool (copy)", "no scratch")], vec![]),
            (vec!["a (ReadLost)"], vec![], vec!["a (ReadLost)"]),
            (vec![], vec![], vec![]),
        ] {
            let mut unseen = entries.iter().copied().map(String::from).collect();
            let expected: Vec<(String, String)> = causes.iter().map(|(p, r)| ((*p).to_owned(), (*r).to_owned())).collect();
            if crate::take_untraced(&mut unseen) != expected || unseen != kept {
                failed.push(entries);
            }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }
}
