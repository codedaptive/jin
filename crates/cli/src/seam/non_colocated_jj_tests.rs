use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::non_colocated_jj::non_colocated_jj;
use super::SeamError;

/// A row: its name, the paths that exist, the folder asked about and the answer expected.
type Row<'a> = (&'a str, &'a [&'a str], &'a str, Result<(), SeamError>);

#[test]
fn non_colocated_jj_refuses_a_jj_workspace_without_its_own_git() {
    let rows: &[Row] = &[
        ("nested .jj under a .git top", &["/r/.git", "/r/nested/.jj"], "/r/nested", Err(SeamError::NotColocatedJj)),
        ("nested .jj, folder below it", &["/r/.git", "/r/nested/.jj"], "/r/nested/x", Err(SeamError::NotColocatedJj)),
        (".jj beside .git", &["/r/.git", "/r/.jj"], "/r", Ok(())),
        (".jj beside .git, folder below", &["/r/.git", "/r/.jj"], "/r/src", Ok(())),
        ("lone .jj, nothing above", &["/j/.jj"], "/j", Err(SeamError::NotColocatedJj)),
        ("child of a lone .jj", &["/j/.jj"], "/j/child", Err(SeamError::NotColocatedJj)),
        ("nothing at all", &[], "/plain/folder", Ok(())),
        (".git below a .jj ancestor", &["/a/.jj", "/a/b/.git"], "/a/b/c", Ok(())),
    ];
    let mut failures = Vec::new();
    for (name, present, folder, want) in rows {
        let present: HashSet<PathBuf> = present.iter().map(PathBuf::from).collect();
        let got = non_colocated_jj(Path::new(folder), &|p| present.contains(p));
        if &got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
