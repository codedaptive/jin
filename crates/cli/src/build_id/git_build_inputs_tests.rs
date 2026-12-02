use super::git_build_inputs;
use crate::integration::scratch_repo::Scratch;

/// A case's name, its change, whether it is clean, whether it commits, and an optional untracked suffix.
type Row = (&'static str, fn(&Scratch), bool, bool, Option<&'static [u8]>);

fn change_binary(repo: &Scratch) {
    let path = repo.0.join("crates/a/src/data.bin");
    std::fs::write(&path, [0u8, 159, 146, 150, 0, 1]).unwrap();
    let commit = repo.git(&[
        "-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "add", "--", "crates/a/src/data.bin",
    ]);
    assert_eq!(commit.code, Some(0), "{commit:?}");
    let commit = repo.git(&[
        "-c", "user.name=zit", "-c", "user.email=zit@example.invalid", "commit", "-q", "-m", "binary",
    ]);
    assert_eq!(commit.code, Some(0), "{commit:?}");
    std::fs::write(path, [0u8, 159, 146, 150, 0, 2]).unwrap();
}

#[test]
fn git_build_inputs_reads_head_and_what_differs() {
    let rows: [Row; 6] = [
        ("clean", |_| {}, true, false, None),
        ("an edited tracked file", |repo| repo.write("crates/a/src/lib.rs", "two\n"), false, false, None),
        ("an untracked file outside crates/", |repo| repo.write("notes.txt", "new\n"), true, false, None),
        ("binary diff bytes", change_binary, false, true, Some(b"")),
        ("untracked bytes", |repo| repo.write("crates/b/new.rs", "new\n"), false, false, Some(b"crates/b/new.rs\0new\n\0")),
        ("binary diff and untracked bytes", |repo| {
            change_binary(repo);
            repo.write("crates/b/new.rs", "new\n");
        }, false, true, Some(b"crates/b/new.rs\0new\n\0")),
    ];
    for (name, change, clean, commits, suffix) in rows {
        let (repo, mut head) = Scratch::committed_crate();
        change(&repo);
        if commits {
            let output = repo.git(&["rev-parse", "HEAD"]);
            assert_eq!(output.code, Some(0), "{name}: {output:?}");
            head = String::from_utf8(output.stdout).unwrap().trim().to_owned();
        }
        let (found, changes) = git_build_inputs(&repo.0);
        assert_eq!(found.as_deref(), Some(head.as_str()), "{name}");
        assert_eq!(changes.is_empty(), clean, "{name}");
        if let Some(suffix) = suffix {
            let diff = procio::run(&procio::Cmd {
                args: ["diff", "--no-ext-diff", "--binary", "HEAD"].map(Into::into).to_vec(),
                cwd: Some(repo.0.clone()),
                ..procio::Cmd::new("git")
            }).unwrap();
            assert_eq!(diff.code, Some(0), "{name}: {diff:?}");
            let mut expected = diff.stdout;
            expected.extend_from_slice(suffix);
            assert_eq!(changes, expected, "{name}");
        }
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
