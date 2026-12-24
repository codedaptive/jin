// codechi:test zit
#[allow(dead_code)]
mod support;
use cjin_store::OpenCall;
use support::both;

#[test]
fn only_the_newest_twenty_unclosed_calls_remain() {
    both(|store| {
        let first = store.start_call(101, 1001).unwrap();
        let second = store.start_call(102, 1002).unwrap();
        let third = store.start_call(103, 1003).unwrap();
        assert!(first < second && second < third);
        store.close_call(second, None).unwrap();
        store.close_call(second, None).unwrap();
        let open = store.unclosed_calls().unwrap();
        assert_eq!(open.iter().map(|c| (c.pid, c.started_ms)).collect::<Vec<_>>(), [(103, 1003), (101, 1001)]);
        assert!(open[0].id > open[1].id);
        for pid in 1..=25 {
            store.start_call(pid, i64::from(pid)).unwrap();
        }
        let open = store.unclosed_calls().unwrap();
        assert_eq!(open.len(), 20);
        assert_eq!(open.iter().map(|c| c.pid).collect::<Vec<_>>(),
            [25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6]);
    });
}

#[test]
fn closing_a_pruned_call_cannot_delete_a_later_call() {
    both(|store| {
        let a = store.start_call(1, 1).unwrap();
        let newer: Vec<_> = (3..=22).map(|pid| store.start_call(pid, i64::from(pid)).unwrap()).collect();
        assert!(store.unclosed_calls().unwrap().iter().all(|call| call.id != a));
        for id in newer {
            store.close_call(id, None).unwrap();
        }
        let b = store.start_call(2, 2).unwrap();
        assert_ne!(b, a);
        assert!(b > a);
        store.close_call(a, None).unwrap();
        assert_eq!(store.unclosed_calls().unwrap(), [OpenCall { id: b, pid: 2, started_ms: 2 }]);
    });
}

