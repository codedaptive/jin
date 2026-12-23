// codechi:test zit
mod stand_ins;

use stand_ins::{id, ran, Repo};
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

macro_rules! read_window_rows {
    ($($name:ident: ($opens:expr, $at:expr, $window:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let mut repo = Repo::new();
            repo.edit("a/src.py", "2");
            repo.reads_window.recovers = Some($opens);
            let (report, result) = repo.prove_picked_on_clock(&AtomicU64::new($at));
            assert_eq!(*repo.reads_window.totals.lock().unwrap(), [Duration::from_secs($window)]);
            assert_eq!(repo.ready_calls.load(Relaxed), 1);
            if $opens {
                assert!(result.is_ok(), "{result:?}; {}", report.text());
                assert_eq!(ran(&report), [id("a/test_one.py")]);
                assert_eq!(repo.reads_window.prunes.load(Relaxed), 0);
            } else {
                assert_eq!(result.err().as_deref(), Some("4:store not ready, nothing run: read budget passed\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, cjin prune first"), "{}", report.text());
                assert!(report.ran.is_empty(), "{}", report.text());
                assert_eq!(repo.reads_window.prunes.load(Relaxed), 1);
            }
        })+
    };
}

read_window_rows! {
    slow_reads_recover_without_widening: (true, 0, 300),
    spent_window_stops_then_prunes: (false, 0, 300),
    window_ends_300_s_after_the_call_starts: (false, 10, 290),
}
