// codechi:test zit
#![cfg(unix)]
use crate::common;

use cjin_ting::{TestFile, Ting};
use cjin_ting_cli::CliTing;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;

fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    let synced = dir.join(format!("{name}.synced"));
    let status = dir.join(format!("{name}.status"));
    std::fs::write(&status, common::ready_status(dir)).unwrap();
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ \"$1\" = status ]; then cat {status:?}; exit 0; fi\nif [ \"$1\" = sync ]; then touch {synced:?}; exit 0; fi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nSYNCED={synced:?}\nif [ -f \"$SYNCED\" ]; then echo '{{\"pending\":0,\"fresh\":true}}'; exit 0; fi\n{body}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir)
}

#[test]
fn test_files_passes_over_a_left_out_stale_listing() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  tests) echo '{"tests":[{"path":"a.rs"}],"staleFiles":["gen/x.rs"],"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"1 file differs on disk from the index: gen/a.rs"}]}}' ;;
  sync|index) touch "$DIR/catch-up" ;;
  *) exit 9 ;;
esac
"#);
    let left_out = BTreeSet::from(["gen".to_owned()]);
    assert_eq!(ting.test_files(&left_out), Ok(vec![TestFile::new("a.rs")]));
    assert!(!dir.path().join("catch-up").exists());
}

#[test]
fn await_ready_passes_over_left_out_stale_files() {
    let mut failures = Vec::new();
    for (name, modified, needing) in [("pending", 2, 0), ("files needing reindex", 0, 2)] {
        if std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let mut status: serde_json::Value = serde_json::from_str(&common::ready_status(top)).unwrap();
            status["pendingChanges"]["modified"] = serde_json::json!(modified);
            status["index"]["filesNeedingReindex"] = serde_json::json!(needing);
            std::fs::write(top.join("status.json"), status.to_string()).unwrap();
            let ting = common::scripted_ting(top, r#"
case "$1" in
  status) echo status >> "$DIR/status-calls"; cat "$DIR/status.json" ;;
  checkpoint) echo checkpoint >> "$DIR/checkpoint-calls"; echo '{"pending":2,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: gen/a.rs, gen/sub/b.rs"}]}}'; exit 3 ;;
  sync|index) echo "$1" >> "$DIR/catch-up-calls" ;;
  *) exit 9 ;;
esac
"#);
            let left_out = BTreeSet::from(["gen".to_owned()]);
            let answer = ting.await_ready(std::time::Instant::now() + std::time::Duration::from_secs(20), &left_out);
            assert_eq!(answer, Ok(()), "{name}");
            assert_eq!(std::fs::read_to_string(top.join("status-calls")).unwrap().lines().count(), 1, "{name}");
            assert_eq!(std::fs::read_to_string(top.join("checkpoint-calls")).unwrap().lines().count(), 1, "{name}");
            assert!(!top.join("catch-up-calls").exists(), "{name}");
        }).is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn check_fresh_uses_left_out_stale_names() {
    for (name, body, names, expect_sync) in [
        (
            "pending_all_left_out",
            r#"echo '{"pending":2,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: gen/a.rs, gen/sub/b.rs"}]}}'; exit 3"#,
            &["gen"][..],
            false,
        ),
        (
            "on_disk_all_left_out",
            r#"echo '{"pending":2,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"2 files differ on disk from the index: gen/a.rs, vendor/b.rs"}]}}'; exit 3"#,
            &["gen", "vendor/b.rs"][..],
            false,
        ),
        (
            "outside_left_out",
            r#"echo '{"pending":2,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: gen/a.rs, src/b.rs"}]}}'; exit 3"#,
            &["gen"][..],
            true,
        ),
        (
            "sibling_prefix_is_not_left_out",
            r#"echo '{"pending":1,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: general/a.rs"}]}}'; exit 3"#,
            &["gen"][..],
            true,
        ),
        (
            "pending_without_names",
            r#"echo '{"pending":2,"fresh":false}'; exit 3"#,
            &["gen"][..],
            true,
        ),
        (
            "more_names_than_listed",
            r#"echo '{"pending":7,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"7 files differ on disk from the index: gen/a.rs, gen/b.rs, +5 more"}]}}'; exit 3"#,
            &["gen"][..],
            true,
        ),
        (
            "fewer_names_than_pending",
            r#"echo '{"pending":3,"fresh":false,"completeness":{"complete":false,"reasons":[{"kind":"stale","detail":"pending: gen/a.rs"}]}}'; exit 3"#,
            &["gen"][..],
            true,
        ),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = ting(dir.path(), name, body);
        let left_out = names.iter().map(|name| (*name).to_owned()).collect::<BTreeSet<_>>();
        assert_eq!(ting.check_fresh(std::time::Instant::now() + std::time::Duration::from_secs(300), &left_out), Ok(()), "{name}");
        assert_eq!(dir.path().join(format!("{name}.synced")).exists(), expect_sync, "{name}");
    }
}
