use super::PendingBatch;
use crate::{FileTime, SavedRun, UnsettledRun};
use std::time::{Duration, UNIX_EPOCH};

fn run(test: &str) -> SavedRun<'_> {
    SavedRun {
        test, key: "k", rows: &[], duration_ms: None, platform: "macos", outcome: "pass",
        reason: None, output: "", caller: "me", group: None,
    }
}

#[test]
fn keeps_the_batch_with_its_run_end_and_metadata() {
    let runs = [run("b"), run("a")];
    let tools = [("rustc".into(), "1.82".into())];
    let replaced = [("a".into(), vec!["old".into()])];
    let kept = ["held".into()];
    let files = [FileTime { source: "cargo:x", file: "tests/a.rs", duration_ms: 813 }];
    let batch = PendingBatch::of(
        UnsettledRun {
            runs: &runs, ended_at: UNIX_EPOCH + Duration::from_secs(1_800_000_001), runner: "cargo",
            root: "crates/x", tools: &tools, files: &files, replaced: &replaced, kept: &kept,
        },
        vec!["id-b".into(), "id-a".into()],
        Some("jin-1"),
    );
    assert_eq!(batch.ids, ["id-b", "id-a"]);
    assert_eq!((batch.ended_ms, batch.build.as_deref()), (1_800_000_001_000, Some("jin-1")));
    assert_eq!((batch.runner.as_str(), batch.root.as_str()), ("cargo", "crates/x"));
    assert_eq!((&batch.tools[..], &batch.replaced[..], &batch.kept[..]), (&tools[..], &replaced[..], &kept[..]));
    assert_eq!(batch.runs().iter().map(|run| run.test).collect::<Vec<_>>(), ["b", "a"]);
    assert_eq!(batch.files(), files);
}
