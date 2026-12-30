// codechi:test zut
use super::unresolved_tests::{unresolved, unresolved_fault};
use super::RowsOnce;
use cjin_rows::{RowSource, WatchRoots};
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

#[test]
fn reads_resolve_or_preserve_the_setup_fault() {
    let temp = tempfile::tempdir().unwrap();
    for (label, resolves) in [
        ("read after a failed set-up", false),
        ("read after a resolving set-up", true),
    ] {
        let mut ctx = unresolved(temp.path());
        if resolves {
            ctx.evaluator = RowsOnce::new(cjin_evaluator::Evaluator::with_visible(
                temp.path(), cjin_tree::CommitTree::from_paths(ctx.tracked.iter()), &ctx.tracked,
            ));
            assert_eq!(RowSource::top(&ctx.evaluator), temp.path(), "{label}");
            continue;
        }
        let hook_calls = Arc::new(AtomicUsize::new(0));
        let hook_count = Arc::clone(&hook_calls);
        let test_thread = std::thread::current().id();
        std::panic::set_hook(Box::new(move |_| {
            if std::thread::current().id() == test_thread {
                hook_count.fetch_add(1, Ordering::Relaxed);
            }
        }));
        let first = std::panic::catch_unwind(AssertUnwindSafe(|| {
            RowSource::top(&ctx.evaluator).to_path_buf()
        }));
        let second = std::panic::catch_unwind(AssertUnwindSafe(|| {
            RowSource::now(&ctx.evaluator, cjin_rows::WT, "a");
        }));
        let roots = std::panic::catch_unwind(AssertUnwindSafe(|| {
            ctx.evaluator.watch_roots(&[], &|| true);
        }));
        let links = std::panic::catch_unwind(AssertUnwindSafe(|| {
            ctx.evaluator.listing_links(".", &|| true);
        }));
        let _ = std::panic::take_hook();
        assert_eq!(hook_calls.load(Ordering::Relaxed), 0, "{label}");
        let expected = unresolved_fault();
        for (attempt, result) in [
            ("top", first.map(|_| ())), ("now", second), ("watch_roots", roots), ("listing_links", links),
        ] {
            let payload = result.unwrap_err();
            let fault = payload.downcast_ref::<crate::context::SetupFailed>()
                .unwrap_or_else(|| panic!("{label}, {attempt}: wrong panic payload"));
            assert_eq!(fault.0, expected, "{label}, {attempt}");
        }
    }
}
