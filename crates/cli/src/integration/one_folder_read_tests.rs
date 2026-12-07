use std::cell::Cell;

use super::scratch_repo::Scratch;
use crate::args::StatusArgs;
use crate::report::Verdict;
use crate::seam::{wired_status_with, StatusSeams};
use receipts::EntryContent;

fn entry_bytes(entries: &[receipts::CoverEntry]) -> usize {
    entries.iter().map(|entry| match &entry.content {
        EntryContent::File { bytes, .. } => bytes.len(),
        EntryContent::Link { target } => target.len(),
        EntryContent::Submodule { commit, uncommitted } => commit.len() + uncommitted.len(),
    }).sum()
}

fn status_shares_folder_and_versions(all_stale: bool) {
    let repo = Scratch::repo();
    let ids: Vec<_> = (0..20).map(|n| format!("c{n:02}")).collect();
    let checks: String = ids.iter().map(|id| format!(
        "[[check]]\nid = \"{id}\"\nkind = \"command\"\nrun = \"git status\"\ncovers = [\"crates/a\"]\n"
    )).collect();
    repo.write("jin.toml", &checks);
    repo.write(".gitignore", "/.jin/\n");
    repo.write("crates/a/src/lib.rs", "first\n");
    repo.write("crates/a/other.txt", "other\n");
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

    let parsed = checks::read_checks(&[checks::CheckFile {
        path: "jin.toml".into(), text: checks,
    }], &|path| repo.0.join(path).is_file());
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    let folder = runners::read_folder(&repo.0).unwrap();
    let folder_bytes = entry_bytes(&runners::covered_code_in(&folder, &parsed.checks[0]).unwrap().entries);
    let reads = Cell::new(0);
    let copies = Cell::new(0);
    let copied_bytes = Cell::new(0);
    let versions = Cell::new(0);
    let seams = StatusSeams {
        read_folder: &|path| {
            reads.set(reads.get() + 1);
            runners::read_folder(path)
        },
        covered_code_in: &|folder, check| {
            copies.set(copies.get() + 1);
            let covered = runners::covered_code_in(folder, check)?;
            copied_bytes.set(copied_bytes.get() + entry_bytes(&covered.entries));
            Ok(covered)
        },
        tool_versions: &|check, path| {
            versions.set(versions.get() + 1);
            runners::tool_versions(check, path)
        },
    };
    let reports = wired_status_with(&repo.0, &StatusArgs::default(), &seams).unwrap();
    assert_eq!(reads.get(), 1);
    assert!(copies.get() <= 1, "{} copies", copies.get());
    assert!(copied_bytes.get() <= folder_bytes, "{} bytes copied, folder has {folder_bytes}", copied_bytes.get());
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
