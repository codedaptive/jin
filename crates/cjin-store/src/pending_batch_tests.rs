use super::PendingBatch;
use crate::{FileTime, SavedRun, UnsettledBuildReads, UnsettledBuildWrites, UnsettledRun};
use cjin_rows::{Row, WT};
use std::time::{Duration, Instant, UNIX_EPOCH};

fn run(test: &str) -> SavedRun<'_> {
    SavedRun {
        test, key: "k", rows: &[], duration_ms: None, platform: "macos", outcome: "pass",
        reason: None, output: "", caller: "me", group: None,
    }
}

#[test]
fn keeps_the_batch_with_its_run_end_metadata_and_builds() {
    let tools = [("rustc".into(), "1.82".into())];
    let replaced = [("a".into(), vec!["old".into()])];
    let kept = ["held".into()];
    let files = [FileTime { source: "cargo:x", file: "tests/a.rs", duration_ms: 813 }];
    let rows = [Row::new(WT, "src/a.rs", "hash")];
    let outputs = ["out.rs".to_string()];
    let ended_at = UNIX_EPOCH + Duration::from_nanos(1_800_000_001_000_000_100);
    for (name, runs, ids, tests) in [
        ("with results", vec![run("b"), run("a")], vec!["id-b".to_string(), "id-a".to_string()], vec!["b", "a"]),
        ("without results", vec![], vec![], vec![]),
    ] {
        let batch = PendingBatch::of(
            UnsettledRun {
                runs: &runs, ended_at, ended_monotonic: Instant::now(), runner: "cargo", root: "crates/x",
                tools: &tools, files: &files, replaced: &replaced, kept: &kept,
                build_reads: &[UnsettledBuildReads { unit: "cargo:x", artifact: "lib", rows: &rows }],
                build_writes: &[UnsettledBuildWrites { unit: "cargo:x", files: &outputs }],
            },
            "owner".into(),
            ids.clone(),
            Some("jin-1"),
        );
        assert_eq!((batch.id.as_str(), &batch.ids), ("owner", &ids), "{name}");
        assert_eq!((batch.ended_ms, batch.build.as_deref()), (1_800_000_001_000, Some("jin-1")), "{name}");
        assert_eq!((batch.runner.as_str(), batch.root.as_str()), ("cargo", "crates/x"), "{name}");
        assert_eq!((&batch.tools[..], &batch.replaced[..], &batch.kept[..]), (&tools[..], &replaced[..], &kept[..]));
        assert_eq!(batch.runs().iter().map(|run| run.test).collect::<Vec<_>>(), tests, "{name}");
        assert_eq!(batch.files(), files, "{name}");
        assert_eq!(
            (batch.builds.ended_at, batch.builds.reads[0].1.as_str(), batch.builds.writes[0].0.as_str()),
            (ended_at, "lib", "cargo:x"),
            "{name}"
        );
    }
}
