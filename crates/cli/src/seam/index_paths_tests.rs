use super::declared::Declared;
use super::index_paths::index_paths;

/// A row: its name, `paths`, how many of them are tracked, `not_checked_out`, and the answer.
type Row = (&'static str, &'static [&'static str], usize, &'static [&'static str], &'static [&'static str]);

fn declared(paths: &[&str], tracked: usize, not_checked_out: &[&str]) -> Declared {
    Declared {
        top: "/nonexistent-top".into(),
        checked: checks::Checked::default(),
        files: Vec::new(),
        paths: paths.iter().map(|p| (*p).into()).collect(),
        tracked,
        not_checked_out: not_checked_out.iter().map(|p| (*p).into()).collect(),
        unchecked: Vec::new(),
    }
}

#[test]
fn index_paths_gives_the_tracked_then_the_not_checked_out() {
    let rows: [Row; 4] = [
        ("tracked then not checked out, each in its order", &["b.rs", "a.rs"], 2, &["z/gone.rs", "c.rs"], &[
            "b.rs",
            "a.rs",
            "z/gone.rs",
            "c.rs",
        ]),
        ("the untracked tail is left out", &["a.rs", "new.rs", "tmp/x.rs"], 1, &["gone.rs"], &["a.rs", "gone.rs"]),
        ("nothing tracked: only the not checked out", &["new.rs"], 0, &["gone.rs"], &["gone.rs"]),
        ("nothing absent: only the tracked", &["a.rs", "new.rs"], 1, &[], &["a.rs"]),
    ];
    for (name, paths, tracked, not_checked_out, want) in rows {
        assert_eq!(index_paths(&declared(paths, tracked, not_checked_out)), want, "{name}");
    }
}
