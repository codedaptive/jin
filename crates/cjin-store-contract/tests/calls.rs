// codechi:test zit
#[allow(dead_code)]
mod support;
use support::{both_handles_inspected, start};

#[test]
fn only_the_newest_twenty_unclosed_calls_remain() {
    both_handles_inspected(|open, _, _| {
        let tagged = open();
        tagged.start_call(&start(30, 30, "/work")).unwrap();
        assert!(tagged.unclosed_calls().unwrap().is_empty());
        tagged.close_call(None).unwrap();
        let mut handles = Vec::new();
        for pid in 1..=25 {
            let handle = open();
            handle.start_call(&start(pid, i64::from(pid), "/work")).unwrap();
            handle.hold_answered(&["held".into()], &[], &[]).unwrap();
            handles.push(handle);
        }
        let open_calls = handles[0].unclosed_calls().unwrap();
        assert_eq!(open_calls.len(), 20);
        assert_eq!(open_calls.iter().map(|c| c.pid).collect::<Vec<_>>(),
            [25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6]);
        let older = open();
        older.start_call(&start(26, 0, "/work")).unwrap();
        older.hold_answered(&["held".into()], &[], &[]).unwrap();
        assert_eq!(older.unclosed_calls().unwrap(), open_calls);
        older.close_call(None).unwrap();
        assert_eq!(older.unclosed_calls().unwrap(), open_calls);
        for handle in &handles[5..] { handle.close_call(None).unwrap(); }
        let later = open();
        later.start_call(&start(2, 2, "/work")).unwrap();
        later.hold_answered(&["held".into()], &[], &[]).unwrap();
        let remaining = later.unclosed_calls().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!((remaining[0].pid, remaining[0].started_ms), (2, 2));
        handles[0].close_call(None).unwrap();
        assert_eq!(later.unclosed_calls().unwrap(), remaining);
    });
}
