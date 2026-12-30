use super::{unchanged_rewrite, write_names};
use crate::{Rewrites, Written};
use cjin_rows::{BeforeRun, Row, WT};
use cjin_tracer::{Process, Traced};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, SystemTime};

#[test]
fn unchanged_rewrite_accounts_for_unresolved_run_and_process_writes() {
    let top = Path::new("repo");
    let started = SystemTime::UNIX_EPOCH + Duration::from_secs(1);
    let record = Written { changed: started, identity: (1, 7), size: 5, mode: 0o644 };
    let rewrites = Rewrites {
        before: BeforeRun::new(&[Row::new(WT, "out", "fixed")], SystemTime::UNIX_EPOCH),
        modes: [("out".into(), record.mode)].into(),
        made: [(top.join("out"), record)].into(),
        locks: Default::default(),
        stamp: Box::new(move |_| Some(record)),
    };
    let mut failures = Vec::new();
    for (label, path, process, unresolved, unresolved_now, unkeyed, expected) in [
        ("unresolved run write", "loop/out", false, true, false, false, false),
        ("unresolved process write", "loop/out", true, true, false, false, false),
        ("run write fails to resolve again", "other", false, false, true, false, false),
        ("process write fails to resolve again", "other", true, false, true, false, false),
        ("run write resolves but fails to key", "other", false, false, false, true, false),
        ("process write resolves but fails to key", "other", true, false, false, true, false),
        ("resolved unrelated write", "other", false, false, false, false, true),
        ("write to the kept key", "out", false, false, false, false, false),
    ] {
        let path = top.join(path);
        let mut run = Traced::default();
        if process {
            run.processes.insert(1, Process {
                writes: [path.clone()].into(),
                unresolved: if unresolved { [path.clone()].into() } else { BTreeSet::new() },
                ..Default::default()
            });
        } else {
            run.writes.insert(path.clone());
            if unresolved { run.unresolved.insert(path); }
        }
        let writes = write_names(&run, top, &mut BTreeSet::new(), |path| (path.to_path_buf(), unresolved_now),
            |path| (path.to_path_buf(), unkeyed));
        let actual = unchanged_rewrite(&rewrites, top, "out", &writes, started, || "fixed".into());
        if actual != expected { failures.push(format!("{label}: expected {expected}, got {actual}")); }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn unchanged_rewrite_keeps_a_link_row_distinct_from_its_made_target() {
    let top = Path::new("repo");
    let started = SystemTime::UNIX_EPOCH + Duration::from_secs(1);
    let record = Written { changed: started, identity: (1, 7), size: 5, mode: 0o644 };
    let mut rewrites = Rewrites {
        before: BeforeRun::new(&[Row::new(WT, "alias", "fixed"), Row::new(WT, "target", "fixed")], SystemTime::UNIX_EPOCH),
        modes: [("alias".into(), record.mode), ("target".into(), record.mode)].into(),
        made: [(top.join("target"), record)].into(),
        locks: Default::default(),
        stamp: Box::new(move |_| Some(record)),
    };
    let mut failures = Vec::new();
    for (label, row, written, expected) in [
        ("link without writes", "alias", None, false),
        ("link with another link written", "alias", Some("other"), false),
        ("link written", "alias", Some("alias"), false),
        ("unchanged made target", "target", None, true),
        ("made target written through another link", "target", Some("other"), false),
    ] {
        let run = Traced { writes: written.into_iter().map(|name| top.join(name)).collect(), ..Default::default() };
        let writes = write_names(&run, top, &mut BTreeSet::new(), |_| (top.join("target"), false),
            |path| (path.to_path_buf(), false));
        let actual = unchanged_rewrite(&rewrites, top, row, &writes, started, || "fixed".into());
        if actual != expected { failures.push(format!("{label}: expected {expected}, got {actual}")); }
    }
    rewrites.made = [(top.join("alias"), record)].into();
    let writes = write_names(&Traced::default(), top, &mut BTreeSet::new(), |path| (path.to_path_buf(), false),
        |path| (path.to_path_buf(), false));
    assert!(unchanged_rewrite(&rewrites, top, "alias", &writes, started, || "fixed".into()));
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn write_names_follows_final_links_and_keeps_partial_names_from_the_trace() {
    let top = Path::new("repo");
    let run = Traced {
        writes: [top.join("alias"), top.join("loop/output"), top.join("blocked/file")].into(),
        unresolved: [top.join("loop/output")].into(),
        processes: [(1, Process {
            writes: [top.join("other"), top.join("blocked/file")].into(),
            unresolved: [top.join("blocked/file")].into(),
            ..Default::default()
        })].into(),
        ..Default::default()
    };
    let mut parents = BTreeSet::new();
    let writes = write_names(&run, top, &mut parents, |path| {
        if path == top.join("alias") { (top.join("pkg/__pycache__/module.pyc"), false) } else { (top.join("target"), false) }
    }, |path| (path.with_extension("keyed"), false));
    assert_eq!(writes.paths, [top.join("pkg/__pycache__/module.pyc"), top.join("loop/output"),
        top.join("target"), top.join("blocked/file")].into());
    assert_eq!(writes.keyed, [top.join("alias.keyed"), top.join("loop/output"),
        top.join("other.keyed"), top.join("blocked/file")].into());
    assert_eq!(parents, ["pkg".to_owned()].into());
}
