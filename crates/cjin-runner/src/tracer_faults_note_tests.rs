// codechi:test zut
use super::tracer_faults_note;

#[test]
fn tracer_faults_note_groups_entries_and_sorts_test_ids() {
    for (faults, expected) in [
        (vec![], vec![]),
        (vec![("/s/tools/sleep (ReadLost)", vec!["z:test", "a:test"]), ("/s/tools/sleep (ReadLost)", vec!["a:test", "m:test"])],
            vec![("/s/tools/sleep (ReadLost)", vec!["a:test", "m:test", "z:test"])]),
        (vec![("reader (NotInjected)", vec!["b:test"]), ("child (ReadLost)", vec!["a:test"])],
            vec![("reader (NotInjected)", vec!["b:test"]), ("child (ReadLost)", vec!["a:test"])]),
    ] {
        let faults = faults.into_iter().map(|(entry, ids)| (entry.to_owned(), ids.into_iter().map(str::to_owned).collect::<Vec<_>>()));
        let note = tracer_faults_note(faults);
        if expected.is_empty() {
            assert_eq!(note, None);
            continue;
        }
        let note = note.unwrap();
        assert!(!note.contains('\n'), "{note}");
        for (entry, ids) in expected {
            assert_eq!(note.matches(entry).count(), 1, "{note}");
            let positions = ids.iter().map(|id| {
                assert_eq!(note.matches(id).count(), 1, "{note}");
                note.find(id).unwrap()
            }).collect::<Vec<_>>();
            assert!(positions.windows(2).all(|p| p[0] < p[1]), "{note}");
        }
    }
}
