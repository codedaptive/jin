use ccvcslib::WorkTreeState;

use super::absence::Absence;
use super::absence_of::absence_of;

/// A row: its name, the path, git's state, the jj patterns (`None` in a git folder), the expected absence.
type Row<'a> = (&'a str, &'a str, WorkTreeState, Option<&'a [String]>, Option<Absence>);

#[test]
fn absence_of_tells_left_out_from_deleted() {
    let src = ["src".to_string()];
    let none: [String; 0] = [];
    let rows: [Row; 9] = [
        ("checked out in git", "src/a.rs", WorkTreeState::CheckedOut, None, None),
        ("checked out in jj", "src/a.rs", WorkTreeState::CheckedOut, Some(&src), None),
        ("skip-worktree in git", "doc/b.md", WorkTreeState::LeftOut, None, Some(Absence::LeftOut)),
        ("skip-worktree outside jj patterns", "doc/b.md", WorkTreeState::LeftOut, Some(&src), Some(Absence::LeftOut)),
        ("skip-worktree inside jj patterns", "src/a.rs", WorkTreeState::LeftOut, Some(&src), Some(Absence::Deleted)),
        ("missing in git", "doc/b.md", WorkTreeState::Missing, None, Some(Absence::Deleted)),
        ("missing outside jj patterns", "doc/b.md", WorkTreeState::Missing, Some(&src), Some(Absence::LeftOut)),
        ("missing inside jj patterns", "src/a.rs", WorkTreeState::Missing, Some(&src), Some(Absence::Deleted)),
        ("missing, jj checks out nothing", "src/a.rs", WorkTreeState::Missing, Some(&none), Some(Absence::LeftOut)),
    ];
    for (name, path, state, patterns, expected) in rows {
        assert_eq!(absence_of(path, state, patterns), expected, "row {name}");
    }
}
