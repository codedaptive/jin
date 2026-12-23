// codechi:test zit
#![cfg(unix)]
use cjin_ting::{Ting, TingError};
use cjin_ting_cli::CliTing;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    let synced = dir.join(format!("{name}.synced"));
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ \"$1\" = sync ]; then touch {synced:?}; exit 0; fi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nSYNCED={synced:?}\n{body}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir)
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
        let ting = if expect_sync {
            ting(dir.path(), name, body).with_catch_up(Duration::from_secs(1))
        } else {
            ting(dir.path(), name, body)
        };
        let left_out = names.iter().map(|name| (*name).to_owned()).collect::<BTreeSet<_>>();
        let answer = ting.check_fresh(&left_out);
        match (expect_sync, answer) {
            (false, Ok(())) => {}
            (true, Err(TingError::Other(why))) => assert!(why.contains("ccting sync"), "{name}: {why}"),
            (expect_sync, answer) => panic!("{name}: expected sync={expect_sync}, got {answer:?}"),
        }
        assert_eq!(dir.path().join(format!("{name}.synced")).exists(), expect_sync, "{name}");
    }
}
