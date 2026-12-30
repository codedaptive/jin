// codechi:test zit
#![cfg(unix)]

use cjin_evaluator::{watch::{FilesWatchSource, SystemWatchClock, TableWatcher}, Evaluator, RepositoryGitView};
use cjin_rows::{Row, RowSource, RunEvidence, WatchJudge, WatchJudgment, WatchMode, WatchReport, WatchRoots, LIST, OUT, UNREADABLE};
use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::time::{Duration, Instant, SystemTime};

#[test]
fn roots_list_top_declared_folders_and_followed_link_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("repo");
    let outside = root.join("outside");
    let empty = root.join("empty");
    let listing = root.join("listing");
    let nested = root.join("nested");
    for folder in [&top, &outside, &empty, &listing, &nested] {
        fs::create_dir(folder).unwrap();
    }
    fs::write(root.join("file"), "input").unwrap();
    symlink(&empty, outside.join("empty-link")).unwrap();
    symlink(&listing, top.join("tests")).unwrap();
    symlink(&nested, listing.join("fixtures")).unwrap();
    symlink(&listing, nested.join("back")).unwrap();
    symlink(&root, listing.join("target")).unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&["../outside".into(), "../file".into()], None);
    fs::remove_file(outside.join("empty-link")).unwrap();
    let roots = evaluator.watch_roots(&["tests/".into()], &|| true);
    assert_eq!(roots.into_iter().collect::<BTreeSet<_>>(), BTreeSet::from([
        top.clone(), outside, empty, listing.clone(), nested.clone(),
    ]));
    assert_eq!(evaluator.listing_links("tests", &|| true), vec![
        (top.join("tests"), listing), (top.join("tests/fixtures"), nested),
    ]);
    let rows = evaluator.list_rows("tests");
    assert_eq!(rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(), ["tests", "tests/fixtures"]);
    assert!(evaluator.listing_links("tests", &|| false).is_empty());
}

#[test]
fn unreadable_target_stays_a_row_without_following_the_link_behind_it() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("repo");
    let locked = root.join("locked");
    let behind = root.join("behind");
    for folder in [&top, &locked, &behind] {
        fs::create_dir(folder).unwrap();
    }
    symlink(&locked, top.join("in")).unwrap();
    symlink(&behind, locked.join("out")).unwrap();
    let permissions = locked.metadata().unwrap().permissions();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0)).unwrap();
    match fs::read_dir(&locked) {
        Ok(_) => {
            fs::set_permissions(&locked, permissions).unwrap();
            eprintln!("SKIP: this process can list a mode-000 folder");
            return;
        }
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied),
    }
    let evaluator = Evaluator::new(&top);
    let roots = evaluator.watch_roots(&[".".into()], &|| true);
    let links = evaluator.listing_links("in", &|| true);
    let rows = evaluator.list_rows("in");
    fs::set_permissions(&locked, permissions).unwrap();
    assert_eq!(roots, vec![top]);
    assert!(links.is_empty());
    assert_eq!(rows, vec![Row::new(LIST, "in", UNREADABLE)]);
}

#[test]
fn a_link_loop_at_the_listing_root_is_unreadable_not_absent() {
    let tmp = tempfile::tempdir().unwrap();
    symlink("loop", tmp.path().join("loop")).unwrap();
    let evaluator = Evaluator::new(tmp.path());
    assert_eq!(evaluator.list_rows("loop"), [Row::new(LIST, "loop", UNREADABLE)]);
    assert!(evaluator.listing_links("loop", &|| true).is_empty());
}

#[test]
fn a_report_under_a_target_uses_each_walk_name_from_start() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("repo");
    let outside = root.join("outside");
    let target = root.join("shared");
    for folder in [&top, &outside, &target] {
        fs::create_dir(folder).unwrap();
    }
    symlink(&target, top.join("fixtures")).unwrap();
    symlink(&target, outside.join("via")).unwrap();
    let evaluator = Evaluator::new(&top).with_outside(&["../outside".into()], None);
    let tracked = BTreeSet::new();
    let source = FilesWatchSource::new(&tracked);
    let repo = repo_fake::Fake(Default::default(), Default::default(), Default::default());
    let git = RepositoryGitView::new(&top, &repo, None);
    let watcher = TableWatcher::new(WatchMode::Files, &source, &SystemWatchClock)
        .judging(&top, &git, &tracked, Some(evaluator.watch_aliases()));
    evaluator.watch_roots(&[".".into()], &|| true);
    fs::remove_file(top.join("fixtures")).unwrap();
    fs::remove_file(outside.join("via")).unwrap();
    assert!(evaluator.listing_links(".", &|| true).is_empty());
    let start = Instant::now();
    let received = start + Duration::from_millis(1);
    let report = WatchReport::Named { received, path: target.join("new") };
    let judge = |read, evidence: &RunEvidence| watcher.judge(
        (SystemTime::UNIX_EPOCH, start), &[read], evidence, std::slice::from_ref(&report),
    );
    let listed = Row::new(LIST, "fixtures", "names:x");
    let run = RunEvidence::default();
    assert_eq!(judge(listed.clone(), &run), WatchJudgment::Changed(top.join("fixtures/new")));
    let declared = evaluator.now(OUT, outside.to_str().unwrap());
    assert_eq!(judge(declared, &run), WatchJudgment::Changed(outside.join("via/new")));
    let own = RunEvidence { created: [target.join("new")].into(), ..run };
    assert_eq!(judge(listed, &own), WatchJudgment::Kept);
}
