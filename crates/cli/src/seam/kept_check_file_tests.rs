use super::kept_check_file::kept_check_file;
use super::SeamError;
use runners::Absence;

/// A row: its name, on disk, the checked-out paths, the listing, tracked by git, jj missing in a jj folder, and the
/// answer.
type Row =
    (&'static str, bool, Vec<String>, Result<Vec<(String, Absence)>, String>, bool, bool, Result<Option<bool>, SeamError>);

#[test]
fn kept_check_file_keeps_proposes_or_refuses() {
    let rows: [Row; 9] = [
        ("on disk and checked out is kept tracked", true, vec!["jin.toml".into()], Ok(vec![]), true, false, Ok(Some(true))),
        ("on disk and untracked is kept untracked", true, vec!["a.rs".into()], Ok(vec![]), false, false, Ok(Some(false))),
        (
            "on disk and listed left out is kept tracked",
            true,
            vec![],
            Ok(vec![("jin.toml".into(), Absence::LeftOut)]),
            true,
            false,
            Ok(Some(true)),
        ),
        (
            "not on disk and listed left out is kept tracked",
            false,
            vec![],
            Ok(vec![("jin.toml".into(), Absence::LeftOut)]),
            true,
            false,
            Ok(Some(true)),
        ),
        (
            "not on disk and listed deleted is proposed",
            false,
            vec![],
            Ok(vec![("jin.toml".into(), Absence::Deleted)]),
            true,
            false,
            Ok(None),
        ),
        ("not on disk and tracked by nothing is proposed", false, vec![], Ok(vec![]), false, false, Ok(None)),
        (
            "listing failed and tracked is a broken run",
            false,
            vec![],
            Err("git ls-files failed".into()),
            true,
            false,
            Err(SeamError::Broke(
                "jin.toml is tracked but not on disk, and the folder's absent paths could not be listed, so left out \
                 and deleted cannot be told apart: git ls-files failed"
                    .into(),
            )),
        ),
        (
            "listing failed, tracked, jj missing is not available",
            false,
            vec![],
            Err("jj: command not found".into()),
            true,
            true,
            Err(SeamError::NotAvailable { tool: "jj".into() }),
        ),
        (
            "listing failed and untracked is proposed",
            false,
            vec![],
            Err("git ls-files failed".into()),
            false,
            false,
            Ok(None),
        ),
    ];
    for (name, on_disk, checked_out, absent, tracked_by_git, jj_missing, want) in rows {
        assert_eq!(kept_check_file(on_disk, &checked_out, &absent, tracked_by_git, jj_missing), want, "{name}");
    }
}
