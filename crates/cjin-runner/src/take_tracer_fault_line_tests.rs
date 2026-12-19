#[test]
fn take_tracer_fault_line_sorts_deduplicates_and_empties() {
    for (entries, expected) in [
        (vec![], vec![]),
        (vec!["/z/tool (NotInjected)", "/a/tool (NotInjected)", "/z/tool (NotInjected)"],
            vec!["/a/tool (NotInjected)", "/z/tool (NotInjected)"]),
        (vec!["/x/tool (NotInjected)"], vec!["/x/tool (NotInjected)"]),
    ] {
        for entry in entries { crate::tracer_fault(entry); }
        let line = crate::take_tracer_fault_line();
        if expected.is_empty() {
            assert_eq!(line, None);
        } else {
            let line = line.unwrap();
            for entry in &expected { assert_eq!(line.matches(*entry).count(), 1, "{line}"); }
            let positions: Vec<_> = expected.iter().map(|entry| line.find(*entry).unwrap()).collect();
            assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{line}");
        }
        assert_eq!(crate::take_tracer_fault_line(), None);
    }
}
