use std::cell::Cell;

use super::scratch_repo::Scratch;
use crate::args::StatusArgs;
use crate::report::Verdict;
use crate::seam::{wired_status_with, StatusSeams};

/// The checks' program, an outside one the test does not look at: it proves status's one folder read and one version
/// read over 20 checks. A `git status` run took about half a second longer than a `true` run, and the test makes 39 runs.
/// Windows has no `true`, so it keeps `git status`.
#[cfg(unix)]
const PROGRAM: &str = "true";
#[cfg(windows)]
const PROGRAM: &str = "git status";

fn status_shares_folder_and_versions(all_stale: bool) {
    let repo = Scratch::repo();
    let ids: Vec<_> = (0..20).map(|n| format!("c{n:02}")).collect();
    let checks: String = ids.iter().map(|id| format!(
        "[[check]]\nid = \"{id}\"\nkind = \"command\"\nrun = \"{PROGRAM}\"\ncovers = [\"crates/a\"]\n"
    )).collect();
    repo.write("jin.toml", &checks);
    repo.write(".gitignore", "/.jin/\n");
    repo.write("crates/a/src/lib.rs", "first\n");
    repo.write("crates/a/other.txt", "other\n");
    repo.write("crates/b/src/lib.rs", "outside\n");
    repo.write("crates/b/other.txt", "outside\n");
    repo.write("top.txt", "outside\n");
    repo.commit("fixture");
    let (code, out, err) = repo.run(&["run"]);
    assert_eq!(code, 0, "{out} {err}");

    repo.write("crates/a/src/lib.rs", "second\n");
    let mut args = vec!["run"];
    args.extend(ids.iter().take(19).map(String::as_str));
    let (code, out, err) = repo.run(&args);
    assert_eq!(code, 0, "{out} {err}");
    if all_stale {
        repo.write("crates/a/src/lib.rs", "third\n");
    }

    // Folder reads made by status.
    let reads = Cell::new(0);
    let entry_range = Cell::new((0usize, 0usize));
    // Digested entries outside the folder read's buffer.
    let copies = Cell::new(0);
    // Entries digested for stale checks.
    let digests = Cell::new(0);
    // Tool-version reads made by status.
    let versions = Cell::new(0);
    let seams = StatusSeams {
        read_folder: &|path| {
            reads.set(reads.get() + 1);
            let folder = runners::read_folder_typed(path)?;
            let range = folder.entries().as_ptr_range();
            entry_range.set((range.start as usize, range.end as usize));
            Ok(folder)
        },
        entry_digest: &|entry| {
            digests.set(digests.get() + 1);
            let address = std::ptr::from_ref(entry) as usize;
            let (start, end) = entry_range.get();
            if !(start..end).contains(&address) {
                copies.set(copies.get() + 1);
            }
            receipts::entry_digest(entry)
        },
        tool_versions: &|check, path| {
            versions.set(versions.get() + 1);
            runners::tool_versions(check, path)
        },
    };
    let reports = wired_status_with(&repo.0, &StatusArgs::default(), &seams).unwrap();
    assert_eq!(reads.get(), 1);
    assert_eq!(copies.get(), 0);
    assert!(digests.get() > 0);
    // crates/a contains exactly two files.
    assert!(digests.get() <= 2 * if all_stale { 20 } else { 1 }, "{} digests", digests.get());
    assert_eq!(versions.get(), 1);
    assert_eq!(reports.len(), 20);
    for report in &reports {
        if all_stale || report.id == "c19" {
            assert_eq!(report.verdict, Verdict::Unproven, "{}", report.id);
            assert_eq!(report.changed, ["crates/a/src/lib.rs"], "{}", report.id);
        } else {
            assert_eq!(report.verdict, Verdict::Receipt(receipts::Verdict::Proven), "{}", report.id);
            assert!(report.receipt.is_some(), "{}", report.id);
        }
    }
}

macro_rules! status_cases {
    ($( $name:ident: $all_stale:expr; )*) => {
        $(#[test] fn $name() { status_shares_folder_and_versions($all_stale); })*
    };
}

status_cases! {
    one_stale: false;
    all_stale: true;
}
