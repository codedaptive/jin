// codechi:test zit
#![cfg(unix)]
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;

fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    let synced = dir.join(format!("{name}.synced"));
    std::fs::write(
        &path,
        format!(
            "#!/bin/sh\nif [ \"$1\" = sync ]; then touch {synced:?}; exit 0; fi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nSYNCED={synced:?}\nif [ -f \"$SYNCED\" ]; then echo '{{\"pending\":0,\"fresh\":true}}'; exit 0; fi\n{body}\n"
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
        let ting = ting(dir.path(), name, body);
        let left_out = names.iter().map(|name| (*name).to_owned()).collect::<BTreeSet<_>>();
        assert_eq!(ting.check_fresh(&left_out), Ok(()), "{name}");
        assert_eq!(dir.path().join(format!("{name}.synced")).exists(), expect_sync, "{name}");
    }
}
