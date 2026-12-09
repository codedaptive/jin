use ccvcslib::WorkTreeState;

use super::absence::Absence;
use super::absence_of::absence_of;

/// A row: its name, the path, git's state, the jj patterns (`None` in a git folder), whether the git patterns leave
/// the path out, whether its file is on disk, and the expected absence.
type Row<'a> = (&'a str, &'a str, WorkTreeState, Option<&'a [String]>, bool, bool, Option<Absence>);

#[test]
fn absence_of_tells_left_out_from_deleted() {
    let src = ["src".to_string()];
    let none: [String; 0] = [];
    let (out, del) = (Some(Absence::LeftOut), Some(Absence::Deleted));
    let rows: [Row; 19] = [
        ("checked out in git", "src/a.rs", WorkTreeState::CheckedOut, None, false, true, None),
        ("checked out in jj", "src/a.rs", WorkTreeState::CheckedOut, Some(&src), false, true, None),
        ("checked out in jj, leaves_out ignored", "src/a.rs", WorkTreeState::CheckedOut, Some(&src), true, true, None),
        (
            "skip-worktree outside jj patterns",
            "doc/b.md",
            WorkTreeState::LeftOut,
            Some(&src),
            false,
            false,
            out,
        ),
        (
            "skip-worktree inside jj patterns",
            "src/a.rs",
            WorkTreeState::LeftOut,
            Some(&src),
            true,
            true,
            del,
        ),
        ("missing outside jj patterns", "doc/b.md", WorkTreeState::Missing, Some(&src), false, false, out),
        ("missing inside jj patterns", "src/a.rs", WorkTreeState::Missing, Some(&src), true, false, del),
        (
            "missing, jj checks out nothing",
            "src/a.rs",
            WorkTreeState::Missing,
            Some(&none),
            false,
            false,
            out,
        ),
        (
            "checked out outside jj patterns",
            "doc/b.md",
            WorkTreeState::CheckedOut,
            Some(&src),
            false,
            true,
            out,
        ),
        (
            "checked out, jj checks out nothing",
            "src/a.rs",
            WorkTreeState::CheckedOut,
            Some(&none),
            false,
            true,
            out,
        ),
        ("git left out, on disk", "doc/b.md", WorkTreeState::CheckedOut, None, true, true, out),
        ("git left out, bit set", "doc/b.md", WorkTreeState::LeftOut, None, true, false, out),
        ("git left out, bit set, on disk", "doc/b.md", WorkTreeState::LeftOut, None, true, true, out),
        ("git left out, missing", "doc/b.md", WorkTreeState::Missing, None, true, false, out),
        ("git checked out, on_disk ignored", "src/a.rs", WorkTreeState::CheckedOut, None, false, false, None),
        ("git bit only, on disk", "src/a.rs", WorkTreeState::LeftOut, None, false, true, None),
        ("git bit only, not on disk", "src/a.rs", WorkTreeState::LeftOut, None, false, false, del),
        ("git missing", "src/a.rs", WorkTreeState::Missing, None, false, false, del),
        ("git missing, on_disk ignored", "src/a.rs", WorkTreeState::Missing, None, false, true, del),
    ];
    let mut failures = Vec::new();
    for (name, path, state, patterns, leaves_out, on_disk, expected) in rows {
        let got = absence_of(path, state, patterns, leaves_out, on_disk);
        if got != expected {
            failures.push(format!("{name}: expected {expected:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
