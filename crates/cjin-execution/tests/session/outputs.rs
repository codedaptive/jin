// codechi:test rit
use super::*;

#[test]
fn a_created_name_cannot_hide_a_tracked_replacement_or_a_sibling_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    for changed in ["scratch", "neighbor"] {
        let mut trace = report();
        trace.reads.insert(top.join("scratch"));
        trace.created = trace.reads.clone();
        trace.reads.insert(top.join(changed));
        let events = (["scratch".into(), "neighbor".into()].into(), false);
        let error = run(&top, trace, &[changed], events, |_, _| {});
        assert!(pending(error, true).contains(&format!("{changed} changed while")));
    }
}

#[test]
fn creation_cannot_hide_another_change_in_the_same_listing() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("dir/scratch"));
    trace.created = trace.reads.clone();
    let events = (["dir/scratch".into(), "dir/other".into()].into(), false);
    let error = run(&top, trace, &[], events, |_, cmd| cmd.rows.push(Row::new(LIST, "dir", "old")));
    assert!(pending(error, true).contains("dir changed while"));
}

#[test]
fn a_bytecode_write_explains_the_package_timestamp_but_not_a_sibling_edit() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir_all(top.join("lib/dan")).unwrap();
    let cache = "lib/dan/__pycache__";
    let file = format!("{cache}/pool.cpython-315.pyc");
    for (first, sibling) in [(true, false), (false, false), (false, true)] {
        tracer_fake::settle(&top, None);
        let mut trace = report();
        let mut events = BTreeSet::from(["lib/dan".into(), file.clone()]);
        if first {
            trace.created.insert(top.join(cache));
        }
        if sibling {
            events.insert("lib/dan/other".into());
        }
        trace.writes.insert(top.join(&file));
        trace.reads.extend([top.join(cache), top.join(&file)]);
        let result = run(&top, trace, &[], (events, false), |eval, cmd| {
            cmd.rows.push(eval.now(LIST, "lib/dan"));
            std::fs::create_dir_all(top.join(cache)).unwrap();
            std::fs::write(top.join(&file), if first { "new" } else { "replacement" }).unwrap();
        });
        if sibling {
            assert!(pending(result, true).contains("lib/dan changed while"));
        } else {
            let (test, _) = result.unwrap();
            assert!(test.leftovers.is_empty());
            assert!(!test.rows.iter().any(|r| r.name.contains("__pycache__")));
        }
    }
}

#[test]
fn another_workers_first_bytecode_cache_does_not_invalidate_a_directory_probe() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("pkg")).unwrap();
    tracer_fake::settle(&top, None);
    let events = (["pkg/__pycache__".into(), "pkg".into()].into(), false);
    run(&top, report(), &[], events, |eval, cmd| {
        cmd.rows.push(eval.now(cjin_rows::STAT, "pkg"));
        std::fs::create_dir(top.join("pkg/__pycache__")).unwrap();
    }).unwrap();
}

#[test]
fn created_programs_and_temp_descendants_never_register_but_a_neighbor_does() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let mut trace = report();
    let root = Path::new("/private/tmp/cj-123-4");
    let child = root.join("pytest/test_case/tools/bash");
    let outside = Path::new("/elsewhere/created");
    let other = Path::new("/private/tmp/cj-123-40/bash");
    trace.created.extend([root.to_owned(), outside.to_owned()]);
    trace.programs = [child, outside.into(), other.into()].map(|p| (p, "hash".into())).into();
    trace.unseen.push(format!("{}/bin/echo (Protected)", root.display()));
    let (test, _) = run(&top, trace, &[], Default::default(), |_, _| {}).unwrap();
    let programs: Vec<_> = test.rows.iter().filter(|r| r.kind == cjin_rows::PROGRAM || r.kind == OUT).collect();
    assert_eq!(programs, [&Row::new(cjin_rows::PROGRAM, other.to_string_lossy(), "hash+x")]);
}

#[test]
fn another_workers_tracked_edit_does_not_refuse_an_unrelated_reader() {
    let top = std::env::current_dir().unwrap();
    let mut trace = report();
    trace.reads.insert(top.join("Cargo.toml"));
    let events = (["other".into()].into(), false);
    let (test, _) = run(&top, trace, &["Cargo.toml", "other"], events, |_, _| {}).unwrap();
    assert!(test.rows.iter().any(|r| r.name == "Cargo.toml"));
}
