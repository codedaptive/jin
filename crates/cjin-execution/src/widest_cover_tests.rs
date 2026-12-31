// codechi:test zut
use super::{widest_cover, Execution, Row, LIST, WT};
use crate::execute::tests::Source;
use std::path::Path;

#[test]
fn tracked_files_and_each_ancestor_once() {
    for (files, expected) in [
        (vec![], vec![Row::new(LIST, ".", "fixed")]),
        (vec!["a.rs", "x/y/z.rs"], vec![
            Row::new(WT, "a.rs", "fixed"), Row::new(WT, "x/y/z.rs", "fixed"),
            Row::new(LIST, ".", "fixed"), Row::new(LIST, "x", "fixed"), Row::new(LIST, "x/y", "fixed"),
        ]),
    ] {
        let ctx = Execution {
            config: &Default::default(), tracked: &files.into_iter().map(String::from).collect(),
            evaluator: &Source::default(), state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]),
            tools: None, events: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        assert_eq!(widest_cover(&ctx).unwrap(), expected);
    }
}

#[test]
fn outside_home_rows() {
    use super::covered;
    use cjin_cases::{JinConfig, ToolFault};
    use cjin_rows::OUT;
    use std::ffi::OsStr;

    let (first, x) = ToolFault::no_home("~/x");
    for (home, outside, expected) in [
        (None, vec!["~/x"], Err(ToolFault::no_home("~/x"))),
        (Some("rel/h"), vec!["~/x"], Err(ToolFault::no_home("~/x"))),
        (None, vec!["~/x", "~/y"], Err((first, format!("{x}\n{}", ToolFault::no_home("~/y").1)))),
        #[cfg(not(windows))]
        (Some("/h"), vec!["~/x"], Ok(vec![Row::new(OUT, "/h/x", "fixed")])),
        #[cfg(windows)]
        (Some(r"C:\h"), vec!["~/x"], Ok(vec![Row::new(OUT, r"C:\h\x", "fixed")])),
    ] {
        let ctx = Execution {
            config: &JinConfig { outside: outside.into_iter().map(String::from).collect(), ..Default::default() },
            tracked: &Default::default(), evaluator: &Source::default(), state: Path::new("/state"),
            tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let actual = covered(&ctx, home.map(OsStr::new))
            .map(|rows| rows.into_iter().filter(|row| row.kind == OUT).collect::<Vec<_>>());
        assert_eq!(actual, expected, "home: {home:?}, outside: {:?}", ctx.config.outside);
    }
}

#[test]
fn declared_outside_entry_is_covered_once_by_its_declared_name() {
    use cjin_evaluator::Evaluator;
    use cjin_rows::{RowSource, OUT};
    use std::collections::BTreeSet;

    for (case, entry, initial, changed) in [
        ("folder", ".", "first", "second"),
        #[cfg(unix)]
        ("link file", "link.bin", "target.bin", "target.bin"),
    ] {
        let top = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let top = plain_path::canonical(top.path(), |e| read_regular::PathKind::from(e) == read_regular::PathKind::Absent).unwrap();
        let declared = outside.path().join(entry);
        std::fs::write(outside.path().join(initial), b"a").unwrap();
        #[cfg(unix)]
        if case == "link file" {
            std::os::unix::fs::symlink(initial, &declared).unwrap();
        }
        let expected = if case == "folder" { outside.path() } else { declared.as_path() };
        let mut names = BTreeSet::from([expected.to_string_lossy().into_owned()]);
        if case == "folder" {
            names.insert(outside.path().join(initial).to_string_lossy().into_owned());
        }
        let config = cjin_cases::JinConfig {
            outside: vec![declared.to_string_lossy().into_owned()], ..Default::default()
        };
        let fresh = || Evaluator::new(&top).with_outside(&config.outside, None);
        let ctx = Execution {
            config: &config, tracked: &Default::default(), evaluator: &fresh(),
            state: Path::new("/state"), tracer: &tracer_fake::Fake::new([]), tools: None, events: None,
            permit: &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed),
        };
        let rows: Vec<_> = widest_cover(&ctx).unwrap().into_iter().filter(|row| row.kind == OUT).collect();
        assert_eq!(rows.iter().map(|row| row.name.clone()).collect::<BTreeSet<_>>(), names, "{case}");
        assert_eq!(rows.len(), names.len(), "{case}");
        let row = rows.iter().find(|row| row.name == expected.to_string_lossy()).unwrap();
        if case == "folder" {
            assert!(row.hash.starts_with("names:"), "{case}: {:?}", row.hash);
        }
        assert_eq!(fresh().current(row), row.hash, "{case}");
        std::fs::write(outside.path().join(changed), b"b").unwrap();
        assert_ne!(fresh().current(row), row.hash, "{case}");
    }
}
