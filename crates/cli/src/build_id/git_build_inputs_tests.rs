use super::git_build_inputs;
use crate::integration::scratch_repo::Scratch;

/// A case's name, what it does to the committed repository, and whether the changes are empty.
type Row = (&'static str, fn(&Scratch), bool);

#[test]
fn git_build_inputs_reads_head_and_what_differs() {
    let rows: [Row; 4] = [
        ("clean", |_| {}, true),
        ("an edited tracked file", |repo| repo.write("crates/a/src/lib.rs", "two\n"), false),
        ("an untracked file under crates/", |repo| repo.write("crates/b/new.rs", "new\n"), false),
        ("an untracked file outside crates/", |repo| repo.write("notes.txt", "new\n"), true),
    ];
    for (name, change, clean) in rows {
        let (repo, head) = Scratch::committed_crate();
        change(&repo);
        let (found, changes) = git_build_inputs(&repo.0);
        assert_eq!(found.as_deref(), Some(head.as_str()), "{name}");
        assert_eq!(changes.is_empty(), clean, "{name}");
    }
    // The same untracked file under crates/ with new contents: its contents reach the changes, not only its name.
    let (repo, _) = Scratch::committed_crate();
    repo.write("crates/b/new.rs", "new\n");
    let (_, first) = git_build_inputs(&repo.0);
    repo.write("crates/b/new.rs", "newer\n");
    let (_, second) = git_build_inputs(&repo.0);
    assert_ne!(first, second, "an untracked file under crates/ rewritten");
    let not_a_repo = Scratch::new();
    assert_eq!(git_build_inputs(&not_a_repo.0), (None, Vec::new()), "not a repository");
}
