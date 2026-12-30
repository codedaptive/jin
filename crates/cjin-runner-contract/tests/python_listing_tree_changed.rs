#[path = "python/fixture.rs"]
mod fixture;
#[path = "../../cjin-execution/tests/support/legacy_watcher.rs"]
mod legacy_watcher;

use cjin_runner::{ListingError, Runner};
use cjin_runner_pytest::Pytest;

#[test]
fn listing_rejects_a_file_rewritten_during_collection() {
    let mut failed = Vec::new();
    for (rewrite, fail) in [(false, false), (true, false), (true, true)] {
        let row = std::panic::catch_unwind(|| {
            fixture::fixture("pytest", &["sample/test_ok.py", "sample/local_helper.py", "sample/conftest.py"], |ctx| {
                let top = ctx.evaluator.top();
                std::fs::write(top.join("sample/test_ok.py"), "import local_helper\ndef test_ok(): assert local_helper.X == 1\n").unwrap();
                std::fs::write(top.join("sample/local_helper.py"), "X = 1\n").unwrap();
                let hook = if fail {
                    "from pathlib import Path\ndef pytest_collection_modifyitems(items):\n    p = Path(__file__).parent / 'local_helper.py'\n    p.write_bytes(p.read_bytes())\ndef pytest_terminal_summary(terminalreporter):\n    terminalreporter.write_line('CJIN_ENV invalid')\n"
                } else if rewrite {
                    "from pathlib import Path\ndef pytest_collection_modifyitems(items):\n    p = Path(__file__).parent / 'local_helper.py'\n    p.write_bytes(p.read_bytes())\n"
                } else { "" };
                std::fs::write(top.join("sample/conftest.py"), hook).unwrap();
                tracer_fake::settle(top, Some(ctx.state));
                let events = |_| {
                    let path = top.join("sample/local_helper.py");
                    std::fs::write(&path, std::fs::read(&path).unwrap()).unwrap();
                    cjin_rows::WatchedChanges { written: ["sample/local_helper.py".to_string()].into(), ..Default::default() }
                };
                let watcher = legacy_watcher::LegacyWatcher(&events);
                let ctx = cjin_execution::Execution { events: if fail { Some(&watcher) } else { None }, ..ctx };
                let result = Pytest::new(ctx).list(&ctx.config.runners[0], "sample");
                if fail {
                    assert!(matches!(result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(_)), stop: None, .. })), "expected changed listing: {:?}", result.err());
                } else if rewrite {
                    assert!(matches!(result, Err(ListingError::Pending { unkept: Some(cjin_runner::Unkept::Changed(ref file)), .. }) if file == "sample/local_helper.py"), "expected changed helper");
                } else {
                    assert!(result.is_ok(), "expected unchanged listing: {:?}", result.err());
                }
            });
        });
        if row.is_err() { failed.push((rewrite, fail)); }
    }
    assert!(failed.is_empty(), "failed rewrite rows: {failed:?}");
}
