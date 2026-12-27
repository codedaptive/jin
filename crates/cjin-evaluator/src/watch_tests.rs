// codechi:test zut
use super::{relevant, Changes};
use notify::{Event, EventHandler, EventKind};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn start() -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(1_000_000_500)
}

fn written(path: &Path) -> Option<SystemTime> {
    match path.file_name()?.to_str()? {
        "written-before" => Some(start() - Duration::from_secs(1)),
        "written-at" => Some(start()),
        "written-after" => Some(start() + Duration::from_secs(1)),
        _ => None,
    }
}

#[test]
fn an_event_is_kept_only_for_a_write_inside_the_run() {
    let mut changes = Changes::new(&std::env::current_dir().unwrap()).unwrap().with_change_times(written);
    let root = changes.root.clone();
    for name in ["written-before", "written-at", "written-after", "gone", "old-write-no-change-time"] {
        changes.handle_event(Ok(Event::new(EventKind::Any).add_path(root.join(name))));
    }
    let expected: BTreeSet<String> = ["written-at", "written-after", "gone", "old-write-no-change-time"].map(String::from).into();
    for _ in 0..2 {
        assert_eq!(changes.kept(start()), expected);
    }
}

#[test]
fn relevant_checks_each_prefix_against_the_walk_rule() {
    let top = Path::new("worktree");
    let empty = BTreeSet::new();
    let tracked = BTreeSet::from([".github/w.yml".to_string()]);
    for (rel, files, include_cache_dir, expected) in [
        (".venv/lib/x.py", Some(&empty), false, None),
        (".venv/lib/x.py", None, false, None),
        (".mypy_cache/CACHEDIR.TAG", None, false, None),
        (".github/w.yml", None, false, None),
        ("target/x", None, false, None),
        ("target-x/y", None, false, Some("target-x/y")),
        ("Pkg/.build/k", None, false, None),
        ("lib/__pycache__", None, true, Some("lib/__pycache__")),
        ("lib/__pycache__/a.pyc", None, true, None),
        (".github/w.yml", Some(&tracked), false, Some(".github/w.yml")),
    ] {
        let actual = relevant(top, &top.join(rel), files, include_cache_dir);
        assert_eq!(actual.as_deref(), expected, "{rel} tracked={files:?}");
    }
}
