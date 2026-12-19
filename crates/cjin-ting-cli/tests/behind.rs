// codechi:test zit
//! Trial 5 item 3 and Dan trial 1 (rulings 27 and 92): `CliTing::check_fresh` reports Ting's staleness from `ccting
//! checkpoint --json` only once Ting is still behind after being asked to catch up, passes when fresh or unsupported
//! (exit 2), and surfaces an uninitialized index.
use cjin_ting::{NotReady, NotYetWhy, Ting, TingError};
use cjin_ting_cli::{CliTing, PAUSE};
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

fn ting(dir: &std::path::Path, name: &str, body: &str) -> CliTing {
    let path = dir.join(name);
    let synced = dir.join(format!("{name}.synced"));
    std::fs::write(&path, format!(
        "#!/bin/sh\nif [ \"$1\" = sync ]; then touch {synced:?}; exit 0; fi\n[ \"$1 $2\" = \"checkpoint --json\" ] || exit 9\nSYNCED={synced:?}\n{body}\n"
    )).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir)
}

#[test]
fn trial5_check_fresh_reports_stale_passes_when_fresh_or_unsupported_and_surfaces_no_index() {
    let dir = tempfile::tempdir().unwrap();
    let stale = ting(dir.path(), "stale", r#"echo '{"pending":1,"fresh":false}'; exit 3"#).with_catch_up(Duration::from_secs(2));
    assert!(matches!(stale.check_fresh(&BTreeSet::new()), Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("1 file pending")),
        "{:?}", stale.check_fresh(&BTreeSet::new()));
    let stale0 = ting(dir.path(), "stale0", r#"echo '{"pending":0,"fresh":false}'; exit 3"#).with_catch_up(Duration::from_secs(2));
    assert!(matches!(stale0.check_fresh(&BTreeSet::new()), Err(TingError::Other(ref why)) if why.starts_with("stale:") && why.contains("not caught up")),
        "{:?}", stale0.check_fresh(&BTreeSet::new()));
    assert!(ting(dir.path(), "fresh", r#"echo '{"pending":0,"fresh":true}'"#).check_fresh(&BTreeSet::new()).is_ok());
    assert!(ting(dir.path(), "old", "exit 2").check_fresh(&BTreeSet::new()).is_ok());
    assert!(ting(dir.path(), "other", r#"echo '{"affectedTests":[]}'"#).check_fresh(&BTreeSet::new()).is_ok());
    let no_index = ting(dir.path(), "no_index", "echo 'Ting not initialized in /tmp' >&2; exit 1");
    assert!(matches!(no_index.check_fresh(&BTreeSet::new()), Err(TingError::NoIndex(_))));
}

#[test]
fn r92_jin_waits_for_ting_to_catch_up_before_refusing() {
    let dir = tempfile::tempdir().unwrap();
    let late = ting(dir.path(), "late", r#"if [ -f "$SYNCED" ]; then echo '{"pending":0,"fresh":true}'; else echo '{"pending":1,"fresh":false}'; exit 3; fi"#).with_catch_up(Duration::from_secs(60));
    assert!(late.check_fresh(&BTreeSet::new()).is_ok(), "{:?}", late.check_fresh(&BTreeSet::new()));
    assert!(dir.path().join("late.synced").is_file(), "Jin did not ask Ting to catch up");
    let behind = ting(dir.path(), "behind", r#"echo '{"pending":2,"fresh":false}'; exit 3"#).with_catch_up(Duration::from_secs(2));
    let refused = behind.check_fresh(&BTreeSet::new());
    assert!(dir.path().join("behind.synced").is_file(), "refused without asking Ting to catch up");
    assert!(matches!(refused, Err(TingError::Other(ref why)) if why.contains("2 files pending") && why.contains("ccting sync")), "{refused:?}");
}

#[test]
fn a_left_out_pending_file_is_caught_up_without_sync() {
    let dir = tempfile::tempdir().unwrap();
    let body = r#"echo '{"pending":1,"fresh":false,"completeness":{"reasons":[{"kind":"stale","detail":"pending: skip.rs"}]}}'; exit 3"#;
    let excluded = ting(dir.path(), "excluded", body).with_catch_up(Duration::from_secs(2));
    assert_eq!(excluded.check_fresh(&BTreeSet::from(["skip.rs".to_string()])), Ok(()));
    assert!(!dir.path().join("excluded.synced").exists());
    let included = ting(dir.path(), "included", body).with_catch_up(Duration::from_secs(2));
    assert!(matches!(included.check_fresh(&BTreeSet::new()), Err(TingError::Other(_))));
    let duplicate = ting(dir.path(), "duplicate", r#"echo '{"pending":2,"fresh":false,"completeness":{"reasons":[{"kind":"stale","detail":"pending: skip.rs"},{"kind":"stale","detail":"1 file differs on disk from the index: skip.rs"}]}}'"#).with_catch_up(Duration::from_secs(2));
    assert!(matches!(duplicate.check_fresh(&BTreeSet::from(["skip.rs".to_string(), "other".to_string()])), Err(TingError::Other(ref why)) if why.contains("stale: 2 files pending in Ting's index")));
}

fn scripted_ting(dir: &std::path::Path, body: &str) -> CliTing {
    let path = dir.join("ccting");
    std::fs::write(&path, format!("#!/bin/sh\nDIR={dir:?}\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    CliTing::new(path, dir)
}

#[test]
fn building_then_ready_never_starts_sync() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
echo ask >> "$DIR/asks"
if [ "$(wc -l < "$DIR/asks")" -le 2 ]; then
    printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR"
    exit 75
fi
echo '{"pending":0,"fresh":true}'
"#).with_catch_up(Duration::from_secs(60));
    assert_eq!(ting.check_fresh(&BTreeSet::new()), Ok(()));
    assert_eq!(std::fs::read_to_string(dir.path().join("asks")).unwrap().lines().count(), 3);
    assert!(!dir.path().join("sync").exists());
}

macro_rules! not_yet_checkpoint_row {
    ($name:ident, $answer:literal, $why:expr, $detail:literal) => {
        #[test]
        fn $name() {
            let dir = tempfile::tempdir().unwrap();
            let ting = scripted_ting(dir.path(), concat!(r#"
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
printf '"#, $answer, r#"\n' "$DIR"
exit 75
"#)).with_catch_up(Duration::from_secs(1));
            let error = ting.check_fresh(&BTreeSet::new()).unwrap_err();
            assert!(matches!(&error, TingError::NotYet { folder, why } if folder == dir.path() && *why == $why), "{error:?}");
            let display = error.to_string();
            assert!(display.contains("cannot run yet"), "{display}");
            assert!(display.contains(dir.path().to_str().unwrap()), "{display}");
            assert!(display.contains($detail), "{display}");
            assert!(!dir.path().join("sync").exists());
        }
    };
}

not_yet_checkpoint_row!(
    still_building_at_window_end,
    r#"{"indexBuild":"building","root":"%s","message":"working"}"#,
    NotYetWhy::Building,
    "still building its index"
);
not_yet_checkpoint_row!(
    queued_at_window_end,
    r#"{"indexBuild":"queued","root":"%s","queuePlace":3,"message":"waiting"}"#,
    NotYetWhy::Queued(3),
    "queued at place 3"
);

#[test]
fn checkpoint_after_the_window_gets_no_new_wait() {
    for (status, body) in [
        (75, r#"printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR""#),
        (3, r#"echo '{"pending":1,"fresh":false}'"#),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
echo ask >> "$DIR/asks"
{body}
exit {status}
"#)).with_catch_up(Duration::ZERO);
        let error = ting.check_fresh(&BTreeSet::new()).unwrap_err();
        match (status, &error) {
            (75, TingError::NotYet { folder, why: NotYetWhy::Building }) => assert_eq!(folder, dir.path()),
            (3, TingError::Other(why)) => assert!(why.contains("1 file pending"), "{why}"),
            _ => panic!("exit {status}: {error:?}"),
        }
        assert_eq!(std::fs::read_to_string(dir.path().join("asks")).unwrap().lines().count(), 1);
        assert!(!dir.path().join("sync").exists());
    }
}

#[test]
fn unreadable_index_build_note_is_a_ting_fault() {
    for (command, status) in [
        ("checkpoint --json", 0),
        ("checkpoint --json", 75),
        ("query x --json --limit 500 -p", 75),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
if [ "$1" = sync ]; then touch "$DIR/sync"; exit 0; fi
[ "$1 $2 $3 $4 $5 $6" = "{command}" ] || [ "$1 $2" = "{command}" ] || exit 9
printf '{{"indexBuild":"queued","root":"%s"}}\n' "$DIR"
exit {status}
"#));
        let error = if command == "checkpoint --json" {
            ting.check_fresh(&BTreeSet::new()).unwrap_err()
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

#[test]
fn silent_checkpoint_reports_silent_not_building() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
[ "$1 $2" = "checkpoint --json" ] || exit 9
exec sleep 30
"#).with_catch_up(Duration::from_secs(1));
    let error = ting.check_fresh(&BTreeSet::new()).unwrap_err();
    assert!(matches!(&error, TingError::NotYet { folder, why: NotYetWhy::Silent(1) } if folder == dir.path()), "{error:?}");
    let display = error.to_string();
    assert!(display.contains("did not answer within 1 s"), "{display}");
    assert!(!display.to_lowercase().contains("building"), "{display}");
}

#[test]
fn an_ask_cut_by_the_window_keeps_the_answer_ting_gave() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
[ "$1 $2" = "checkpoint --json" ] || exit 9
if [ -f "$DIR/asked" ]; then exec sleep 30; fi
touch "$DIR/asked"
printf '{"indexBuild":"building","root":"%s","message":"working"}\n' "$DIR"
exit 75
"#).with_catch_up(Duration::from_secs(10));
    let error = ting.check_fresh(&BTreeSet::new()).unwrap_err();
    assert!(matches!(&error, TingError::NotYet { folder, why: NotYetWhy::Building } if folder == dir.path()), "{error:?}");
}

#[test]
fn pending_and_building_share_the_window_across_freshness_asks() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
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
"#).with_catch_up(Duration::from_secs(10));
    let first = ting.check_fresh(&BTreeSet::new());
    assert!(matches!(first, Err(TingError::NotYet { ref folder, why: NotYetWhy::Building }) if folder == dir.path()), "{first:?}");
    assert!(dir.path().join("sync").exists());
    std::fs::write(dir.path().join("phase-b"), "").unwrap();
    std::thread::sleep(PAUSE + Duration::from_millis(50));
    let second = ting.check_fresh(&BTreeSet::new());
    assert!(matches!(second, Err(TingError::NotYet { ref folder, why: NotYetWhy::Building }) if folder == dir.path()), "{second:?}");
    assert_eq!(std::fs::read_to_string(dir.path().join("phase-b-asks")).unwrap().lines().count(), 1);
}

#[test]
fn plain_text_checkpoint_is_a_ting_fault() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
[ "$1 $2" = "checkpoint --json" ] || exit 9
echo 'all good'
exit 0
"#);
    let answer = ting.check_fresh(&BTreeSet::new());
    assert!(matches!(answer, Err(TingError::Other(ref why)) if why.contains("plain text") && why.contains("all good")), "{answer:?}");
}

#[test]
fn readiness_asks_once_without_sync_and_respects_its_bound() {
    for (body, expected) in [
        (r#"echo '{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":2,"removed":0},"rebuildInProgress":false,"index":{"state":"complete"}}'"#, NotReady::Stale("pending changes: 0 added, 2 modified, 0 removed".into())),
        ("exec sleep 30", NotReady::Silent(1)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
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

#[test]
fn later_query_building_or_queued_returns_not_ready_after_one_ask() {
    for (answer, why) in [
        (r#"{"indexBuild":"building","root":"%s","message":"working"}"#, NotYetWhy::Building),
        (r#"{"indexBuild":"queued","root":"%s","queuePlace":3}"#, NotYetWhy::Queued(3)),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let ting = scripted_ting(dir.path(), &format!(r#"
[ "$1 $2 $3 $4 $5 $6 $7" = "query x --json --limit 500 -p $DIR" ] || exit 9
echo ask >> "$DIR/queries"
printf '{answer}\n' "$DIR"
exit 75
"#));
        assert_eq!(ting.declared("x"), Err(TingError::NotReady(NotReady::NotYet(why))));
        assert_eq!(std::fs::read_to_string(dir.path().join("queries")).unwrap().lines().count(), 1);
    }
}

#[test]
fn sync_outlives_the_catch_up_window() {
    let dir = tempfile::tempdir().unwrap();
    let ting = scripted_ting(dir.path(), r#"
if [ "$1" = sync ]; then
    mkdir "$DIR/sync-lock" 2>/dev/null || exit 0
    echo $$ > "$DIR/syncpid"
    exec sleep 30
fi
[ "$1 $2" = "checkpoint --json" ] || exit 9
echo '{"pending":1,"fresh":false}'
exit 3
"#).with_catch_up(Duration::from_secs(10));
    let answer = ting.check_fresh(&BTreeSet::new());
    let pidfile = dir.path().join("syncpid");
    let pid = (0..1200).find_map(|_| {
        let pid = std::fs::read_to_string(&pidfile).ok().filter(|pid| pid.ends_with('\n'));
        if pid.is_none() { std::thread::sleep(Duration::from_millis(25)); }
        pid
    }).expect("the sync stand-in never wrote its pid");
    let pid = pid.trim();
    let state = std::process::Command::new("ps").args(["-o", "stat=", "-p", pid]).output().unwrap();
    let state = String::from_utf8_lossy(&state.stdout).trim().to_string();
    let killed = std::process::Command::new("kill").arg(pid).status().unwrap();
    assert!(matches!(answer, Err(TingError::Other(ref why)) if why.contains("1 file pending") && why.contains("ccting sync")), "{answer:?}");
    assert!(!state.is_empty() && !state.starts_with('Z'), "sync process {pid} was not running: {state:?}");
    assert!(killed.success(), "could not clean up sync process {pid}");
}
