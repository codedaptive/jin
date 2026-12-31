// codechi:test zut
use crate::exit_stop_line::exit_stop_line;
use crate::save_kept::save_kept;
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn a_failed_save_marks_the_flag_the_exit_line_reads() {
    let store = "4:store not ready, results not kept: the store is locked\ntool fault: store-not-ready; slower path: The same command once the store is ready; if it stays slow, ccjin prune first";
    let git = "4:git rev-parse: failed\ntool fault: git; slower path: the same command once git answers";
    for (case, error, earlier, kept, ending) in [
        ("store error", store, None, false, "what finished is not kept."),
        ("store refusal", git, Some(store), false, "what finished is not kept."),
        ("tool fault", git, None, true, "what finished is saved."),
        ("tool fault refusal", git, Some(git), true, "what finished is saved."),
    ] {
        let failed = AtomicBool::new(false);
        assert_eq!(save_kept(error, earlier, &failed), kept, "{case}");
        assert_eq!(failed.load(Ordering::Relaxed), !kept, "{case}");
        let line = exit_stop_line(&AtomicBool::new(false), &failed, 0);
        assert!(line.as_deref().is_some_and(|line| line.ends_with(ending)), "{case}: {line:?}");
    }
}
