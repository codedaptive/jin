// codechi:test zit
#[cfg(unix)]
use cjin_ting::NotYetWhy;
use cjin_ting::{NotReady, TestFile, Ting, TingError};
#[cfg(unix)]
use cjin_ting_cli::{CliTing, PAUSE};
use std::collections::BTreeSet;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

#[cfg(unix)]
fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    let synced = dir.join(format!("{name}.synced"));
    let status = dir.join(format!("{name}.status"));
    std::fs::write(&status, common::ready_status(dir)).unwrap();
    std::fs::write(&path, format!(
        "#!/bin/sh\nif [ \"$1\" = status ]; then cat {status:?}; exit 0; fi\nif [ \"$1\" = sync ]; then touch {synced:?}; exit 0; fi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nSYNCED={synced:?}\n{body}\n"
    )).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir)
}

#[cfg(unix)]
#[test]
fn trial5_check_fresh_reports_stale_passes_when_fresh_or_unsupported_and_surfaces_no_index() {
    let dir = tempfile::tempdir().unwrap();
    let stale = ting(dir.path(), "stale", r#"echo '{"pending":1,"fresh":false}'; exit 3"#).with_catch_up(Duration::from_secs(1));
    assert!(matches!(stale.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("1 file pending")),
        "{:?}", stale.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()));
    let stale0 = ting(dir.path(), "stale0", r#"echo '{"pending":0,"fresh":false}'; exit 3"#).with_catch_up(Duration::from_secs(1));
    assert!(matches!(stale0.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("not caught up")),
        "{:?}", stale0.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()));
    let unnamed = ting(dir.path(), "unnamed", r#"echo '{}'; exit 3"#).with_catch_up(Duration::from_secs(1));
    let answer = unnamed.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new());
    assert!(matches!(answer, Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("not caught up")), "{answer:?}");
    assert_eq!(
        ting(dir.path(), "late_pending", r#"echo '{"head":"x","dirtyHash":null,"fresh":true,"waitedMs":0,"timedOut":false,"notReadInTime":["pending"]}'"#).check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()),
        Err(TingError::NotReady(NotReady::Incomplete("ccting checkpoint did not read in time: pending".into())))
    );
    assert!(!dir.path().join("late_pending.synced").exists());
    assert_eq!(
        ting(dir.path(), "invalid_not_read", r#"echo '{"pending":0,"fresh":true,"notReadInTime":"x"}'"#).check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()),
        Err(TingError::NotReady(NotReady::Incomplete(r#"ccting checkpoint gave a state Jin does not know: {"pending":0,"fresh":true,"notReadInTime":"x"}"#.into())))
    );
    assert!(!dir.path().join("invalid_not_read.synced").exists());
    assert!(ting(dir.path(), "null_not_read", r#"echo '{"pending":0,"fresh":true,"notReadInTime":null}'"#).check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).is_ok());
    assert!(ting(dir.path(), "late_other", r#"echo '{"pending":0,"fresh":true,"notReadInTime":["headCount"]}'"#).check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).is_ok());
    assert!(ting(dir.path(), "fresh", r#"echo '{"pending":0,"fresh":true}'"#).check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).is_ok());
    assert!(ting(dir.path(), "old", "exit 2").check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).is_ok());
    assert!(ting(dir.path(), "other", r#"echo '{"affectedTests":[]}'"#).check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).is_ok());
    let no_index = ting(dir.path(), "no_index", "echo 'Ting not initialized in /tmp' >&2; exit 1");
    assert!(matches!(no_index.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Err(TingError::NoIndex(_))));
}

#[cfg(unix)]
#[test]
fn r92_jin_waits_for_ting_to_catch_up_before_refusing() {
    let dir = tempfile::tempdir().unwrap();
    let late = ting(dir.path(), "late", r#"if [ -f "$SYNCED" ]; then echo '{"pending":0,"fresh":true}'; else echo '{"pending":1,"fresh":false}'; exit 3; fi"#).with_catch_up(Duration::from_secs(60));
    assert!(late.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).is_ok(), "{:?}", late.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()));
    assert!(dir.path().join("late.synced").is_file(), "Jin did not ask Ting to catch up");
    let behind = ting(dir.path(), "behind", r#"if [ -f "$SYNCED" ]; then echo '{"pending":2,"fresh":false}'; else echo '{"pending":1,"fresh":false}'; fi; exit 3"#).with_catch_up(Duration::from_secs(2));
    let refused = behind.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new());
    assert!(matches!(refused, Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("2 files pending") && why.contains("ccting sync")), "{refused:?}");
}

use crate::common;

#[cfg(unix)]
#[test]
fn check_fresh_sync_holds_later_idle_test_listing() {
    let dir = tempfile::tempdir().unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
case "$1" in
  --version) echo '1.1.6 (abc)' ;;
  checkpoint)
    echo x >> "$DIR/checkpoints"
    if [ "$(wc -l < "$DIR/checkpoints")" -eq 1 ]; then echo '{"pending":1,"fresh":false}'; exit 3; fi
    echo '{"pending":0,"fresh":true}' ;;
  sync) echo x >> "$DIR/sync-calls" ;;
  status) printf '{"initialized":true,"projectPath":"%s","version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}\n' "$DIR" ;;
  tests)
    echo x >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -eq 1 ]; then
      echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}'
    else echo '{"tests":[{"path":"tests/example.rs","level":"zit"}],"completeness":{"complete":true,"reasons":[]}}'; fi ;;
  *) exit 9 ;;
esac
"#).with_catch_up(Duration::from_secs(2)).with_question_bound(Duration::from_secs(2));
    assert_eq!(ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Ok(()));
    let result = ting.test_files(&BTreeSet::new());
    let calls = std::fs::read_to_string(dir.path().join("tests-calls")).unwrap_or_default().lines().count();
    let syncs = std::fs::read_to_string(dir.path().join("sync-calls")).unwrap_or_default().lines().count();
    assert_eq!((result, calls, syncs), (Ok(vec![TestFile { path: "tests/example.rs".into(), level: Some("zit".into()) }]), 2, 1));
}

#[test]
fn check_fresh_then_test_files_in_one_window_start_one_sync() {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let body = r#"
case "$1" in
  --version) [ "$#" = 1 ] || exit 9; echo '1.1.6 (abc)' ;;
  checkpoint)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    echo ask >> "$DIR/checkpoint-calls"
    case "$(wc -l < "$DIR/checkpoint-calls" | tr -d ' ')" in
      1|3) echo '{"pending":1,"fresh":false}'; exit 3 ;;
      2) echo 'all good' ;;
      *) echo '{"pending":0,"fresh":true}' ;;
    esac ;;
  tests)
    [ "$#" = 4 ] && [ "$2" = --json ] && [ "$3" = -p ] && [ "$4" = "$DIR" ] || exit 9
    echo ask >> "$DIR/tests-calls"
    if [ "$(wc -l < "$DIR/tests-calls")" -eq 1 ]; then
      echo '{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}'
    else
      echo '{"tests":[{"path":"tests/stale.rs"}],"completeness":{"complete":true}}'
    fi ;;
  status)
    [ "$#" = 3 ] && [ "$2" = --json ] && [ "$3" = "$DIR" ] || exit 9
    printf '{"initialized":true,"version":"1.1.6","projectPath":"%s","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}\n' "$DIR" ;;
  sync) echo sync >> "$DIR/sync-calls" ;;
  *) exit 9 ;;
esac
"#;
    #[cfg(windows)]
    let body = r#"
$ErrorActionPreference = 'Stop'
function Count-Calls($verb) {
    Add-Content -LiteralPath "$DIR\$verb-calls" -Value ask
    (Get-Content -LiteralPath "$DIR\$verb-calls" | Measure-Object).Count
}
switch -CaseSensitive ($args[0]) {
    '--version' {
        if ($args.Count -ne 1) { exit 9 }
        [Console]::Out.Write("1.1.6 (abc)`n")
    }
    'checkpoint' {
        if ($args.Count -ne 3 -or $args[1] -ne '--json' -or $args[2] -ne $DIR) { exit 9 }
        $calls = Count-Calls checkpoint
        if ($calls -in 1,3) {
            [Console]::Out.Write('{"pending":1,"fresh":false}' + "`n")
            exit 3
        }
        if ($calls -eq 2) { [Console]::Out.Write("all good`n"); exit 0 }
        [Console]::Out.Write('{"pending":0,"fresh":true}' + "`n")
    }
    'tests' {
        if ($args.Count -ne 4 -or $args[1] -ne '--json' -or $args[2] -ne '-p' -or $args[3] -ne $DIR) { exit 9 }
        if ((Count-Calls tests) -eq 1) {
            [Console]::Out.Write('{"tests":[],"completeness":{"complete":false,"reasons":[{"kind":"incomplete-index","detail":"indexing files"}]}}' + "`n")
        } else {
            [Console]::Out.Write('{"tests":[{"path":"tests/stale.rs"}],"completeness":{"complete":true}}' + "`n")
        }
    }
    'status' {
        if ($args.Count -ne 3 -or $args[1] -ne '--json' -or $args[2] -ne $DIR) { exit 9 }
        [Console]::Out.Write('{"initialized":true,"version":"1.1.6","projectPath":"' + $DIR.Replace('\','\\') + '","pendingChanges":{"added":3,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"}}' + "`n")
    }
    'sync' { Add-Content -LiteralPath "$DIR\sync-calls" -Value sync }
    default { exit 9 }
}
"#;
    let ting = common::scripted_ting(dir.path(), body).with_catch_up(Duration::from_secs(60));
    assert_eq!(ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Err(TingError::NotReady(NotReady::PlainText("all good".into()))));
    assert_eq!(ting.test_files(&BTreeSet::new()), Ok(vec![TestFile::new("tests/stale.rs")]));
    common::settled(dir.path());
    assert_eq!(std::fs::read_to_string(dir.path().join("sync-calls")).unwrap().lines().count(), 1);
}

#[test]
fn a_folder_ting_has_not_indexed_is_named_as_such() {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let body = r#"echo 'nothing indexed under "crates/a"' >&2; exit 1"#;
    #[cfg(windows)]
    let body = r#"
[Console]::Error.Write('nothing indexed under "crates/a"' + "`n")
exit 1
"#;
    let ting = common::scripted_ting(dir.path(), body);
    assert_eq!(ting.declared("x"), Err(TingError::NothingIndexedUnder("crates/a".into())));
}

#[test]
fn a_folder_with_nothing_indexed_gives_nothing_indexed_under_for_declared_all_and_mentioned_all() {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let body = r#"echo 'nothing indexed under "crates/a"' >&2; exit 1"#;
    #[cfg(windows)]
    let body = r#"
[Console]::Error.Write('nothing indexed under "crates/a"' + "`n")
exit 1
"#;
    let ting = common::scripted_ting(dir.path(), body);
    let end = std::time::Instant::now() + Duration::from_secs(3600);
    for (name, result) in [
        ("declared_all", ting.declared_all(&["x".into()], "crates/a", end).map(|_| ())),
        ("mentioned_all", ting.mentioned_all(&["x".into()], "crates/a", end).map(|_| ())),
    ] {
        assert_eq!(result, Err(TingError::NothingIndexedUnder("crates/a".into())), "{name}");
    }
}

#[test]
fn reach_answers_nothing_indexed_under_naming_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    let body = r#"echo 'nothing indexed under "crates/a"' >&2; exit 1"#;
    #[cfg(windows)]
    let body = r#"
[Console]::Error.Write('nothing indexed under "crates/a"' + "`n")
exit 1
"#;
    let ting = common::scripted_ting(dir.path(), body);
    assert_eq!(
        ting.reach(&["crates/a/x.rs".into()]),
        Err(TingError::NothingIndexedUnder("crates/a".into()))
    );
}

#[cfg(unix)]
#[test]
fn building_then_ready_never_starts_sync() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
echo ask >> "$DIR/asks"
if [ "$(wc -l < "$DIR/asks")" -le 2 ]; then
    printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR"
    exit 75
fi
echo '{"pending":0,"fresh":true}'
"#).with_catch_up(Duration::from_secs(60));
    assert_eq!(ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Ok(()));
    assert_eq!(std::fs::read_to_string(dir.path().join("asks")).unwrap().lines().count(), 3);
    assert!(!dir.path().join("sync").exists());
}

#[cfg(unix)]
macro_rules! not_yet_checkpoint_row {
    ($name:ident, $answer:literal, $why:expr, $detail:literal) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
            let ting = common::scripted_ting(dir.path(), concat!(r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
printf '"#, $answer, r#"\n' "$DIR"
exit 75
"#)).with_catch_up(Duration::from_secs(1));
            let error = ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).unwrap_err();
            assert!(matches!(&error, TingError::NotYet { folder, why } if folder == dir.path() && *why == $why), "{error:?}");
            let display = error.to_string();
            assert!(display.contains("cannot run yet"), "{display}");
            assert!(display.contains(dir.path().to_str().unwrap()), "{display}");
            assert!(display.contains($detail), "{display}");
            assert!(!dir.path().join("sync").exists());
        }
    };
}

#[cfg(unix)]
not_yet_checkpoint_row!(
    still_building_at_window_end,
    r#"{"indexBuild":"building","root":"%s","message":"working"}"#,
    NotYetWhy::Building,
    "still building its index"
);
#[cfg(unix)]
not_yet_checkpoint_row!(
    queued_at_window_end,
    r#"{"indexBuild":"queued","root":"%s","queuePlace":3,"message":"waiting"}"#,
    NotYetWhy::Queued(3),
    "queued at place 3"
);

#[cfg(unix)]
#[test]
fn checkpoint_after_the_window_gets_no_new_wait() {
    for (status, body) in [
        (75, r#"printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR""#),
        (3, r#"echo '{"pending":1,"fresh":false}'"#),
    ] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
        let ting = common::scripted_ting(dir.path(), &format!(r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
echo ask >> "$DIR/asks"
{body}
exit {status}
"#)).with_catch_up(Duration::ZERO);
        let error = ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).unwrap_err();
        match (status, &error) {
            (75, TingError::NotYet { folder, why: NotYetWhy::Building }) => assert_eq!(folder, dir.path()),
            (3, TingError::Other(why)) => assert!(why.contains("1 file pending"), "{why}"),
            _ => panic!("exit {status}: {error:?}"),
        }
        assert_eq!(std::fs::read_to_string(dir.path().join("asks")).unwrap().lines().count(), 1);
        assert!(!dir.path().join("sync").exists());
    }
}

#[cfg(unix)]
#[test]
fn unreadable_index_build_note_is_a_ting_fault() {
    for (command, status) in [
        ("checkpoint --json", 0),
        ("checkpoint --json", 75),
        ("query x --json --limit 500 -p", 75),
    ] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
        let ting = common::scripted_ting(dir.path(), &format!(r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2 $3 $4 $5 $6" = "{command}" ] || [ "$1 $2" = "{command}" ] || exit 9
printf '{{"indexBuild":"queued","root":"%s","queuePlace":"unknown"}}\n' "$DIR"
exit {status}
"#));
        let error = if command == "checkpoint --json" {
            ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).unwrap_err()
        } else {
            ting.declared("x").unwrap_err()
        };
        if command == "checkpoint --json" {
            assert!(matches!(&error, TingError::Other(why) if why.contains("indexBuild")), "{command} exit {status}: {error:?}");
        } else {
            assert!(matches!(&error, TingError::NotReady(NotReady::Failed(why)) if why.contains("indexBuild")), "{command} exit {status}: {error:?}");
        }
        assert!(!dir.path().join("sync").exists());
    }
}

#[cfg(unix)]
#[test]
fn silent_checkpoint_reports_silent_not_building() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
exec sleep 30
"#).with_catch_up(Duration::from_secs(1));
    let error = ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).unwrap_err();
    assert!(matches!(&error, TingError::NotYet { folder, why: NotYetWhy::Silent(1) } if folder == dir.path()), "{error:?}");
    let display = error.to_string();
    assert!(display.contains("did not answer within 1 s"), "{display}");
    assert!(!display.to_lowercase().contains("building"), "{display}");
}

#[cfg(unix)]
#[test]
fn an_ask_cut_by_the_window_keeps_the_answer_ting_gave() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
if [ -f "$DIR/asked" ]; then exec sleep 30; fi
touch "$DIR/asked"
printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR"
exit 75
"#).with_catch_up(Duration::from_secs(2));
    let error = ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()).unwrap_err();
    assert!(matches!(&error, TingError::NotYet { folder, why: NotYetWhy::Building } if folder == dir.path()), "{error:?}");
}

#[cfg(unix)]
#[test]
fn pending_and_building_share_the_window_across_freshness_asks() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("ready.json"), common::ready_status(dir.path())).unwrap();
    let ting = common::scripted_ting(dir.path(), r#"
if [ "$1" = status ]; then cat "$DIR/ready.json"; exit 0; fi
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
if [ -f "$DIR/phase-b" ]; then
    echo ask >> "$DIR/phase-b-asks"
    if [ "$(wc -l < "$DIR/phase-b-asks")" -gt 1 ]; then
        echo '{"pending":0,"fresh":true}'
        exit 0
    fi
elif [ ! -f "$DIR/sync" ]; then
    echo '{"pending":1,"fresh":false}'
    exit 3
fi
printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR"
exit 75
"#).with_catch_up(Duration::from_secs(2));
    let first = ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new());
    assert!(matches!(first, Err(TingError::NotYet { ref folder, why: NotYetWhy::Building }) if folder == dir.path()), "{first:?}");
    assert!(dir.path().join("sync").exists());
    std::fs::write(dir.path().join("phase-b"), "").unwrap();
    std::thread::sleep(PAUSE + Duration::from_millis(50));
    let second = ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new());
    assert!(matches!(second, Err(TingError::NotYet { ref folder, why: NotYetWhy::Building }) if folder == dir.path()), "{second:?}");
    assert_eq!(std::fs::read_to_string(dir.path().join("phase-b-asks")).unwrap().lines().count(), 1);
}

#[cfg(unix)]
#[test]
fn plain_text_checkpoint_is_not_ready() {
    for (name, body, expected) in [
        ("plain", "echo 'all good'", "all good"),
        ("empty", "exit 0", ""),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = ting(dir.path(), name, body);
        assert_eq!(ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &BTreeSet::new()), Err(TingError::NotReady(NotReady::PlainText(expected.into()))), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn readiness_asks_once_without_sync_and_respects_its_bound() {
    for (body, expected) in [
        (r#"printf '{"initialized":true,"projectPath":"%s","version":"1.1.2","pendingChanges":{"added":0,"modified":2,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}\n' "$DIR""#, NotReady::Stale("pending changes: 0 added, 2 modified, 0 removed".into())),
        ("exec sleep 30", NotReady::Silent(1)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = common::scripted_ting(dir.path(), &format!(r#"
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2 $3" = "status --json $DIR" ] || exit 9
echo ask >> "$DIR/asks"
{body}
"#));
        let ting = if matches!(expected, NotReady::Silent(_)) { ting.with_ready_bound(Duration::from_secs(1)) } else { ting };
        assert_eq!(ting.ready(), Err(expected));
        assert_eq!(std::fs::read_to_string(dir.path().join("asks")).unwrap().lines().count(), 1);
        assert!(!dir.path().join("sync").exists());
    }
}

#[cfg(unix)]
#[test]
fn later_query_building_or_queued_returns_not_ready_after_one_ask() {
    for (answer, why) in [
        (r#"{"indexBuild":"building","root":"%s","message":"working"}"#, NotYetWhy::Building),
        (r#"{"indexBuild":"queued","root":"%s","queuePlace":3}"#, NotYetWhy::Queued(3)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = common::scripted_ting(dir.path(), &format!(r#"
[ "$1 $2 $3 $4 $5 $6 $7" = "query x --json --limit 500 -p $DIR" ] || exit 9
echo ask >> "$DIR/queries"
printf '{answer}\n' "$DIR"
exit 75
"#));
        assert_eq!(ting.declared("x"), Err(TingError::NotReady(NotReady::NotYet(why))));
        assert_eq!(std::fs::read_to_string(dir.path().join("queries")).unwrap().lines().count(), 1);
    }
}
