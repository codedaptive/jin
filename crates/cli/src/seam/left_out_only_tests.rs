use super::left_out_only::left_out_only;
use super::SeamError;
use runners::Absence;

/// A row: its name, the listing, whether `.jj` is there, whether jj is installed, and the answer.
type Row = (&'static str, Result<Vec<(String, Absence)>, String>, bool, bool, Result<Vec<String>, SeamError>);

#[test]
fn left_out_only_keeps_left_out_paths_or_names_why_the_listing_stopped() {
    let broke = "the paths this folder leaves out cannot be listed: jj: no such workspace";
    let rows: [Row; 5] = [
        (
            "mixed left out and deleted keeps left out in order",
            Ok(vec![
                ("b/x.rs".into(), Absence::LeftOut),
                ("a/gone.rs".into(), Absence::Deleted),
                ("a/y.rs".into(), Absence::LeftOut),
            ]),
            false,
            true,
            Ok(vec!["b/x.rs".into(), "a/y.rs".into()]),
        ),
        ("empty listing gives none", Ok(vec![]), true, true, Ok(vec![])),
        (
            "jj folder, jj not installed",
            Err("jj: no such workspace".into()),
            true,
            false,
            Err(SeamError::NotAvailable { tool: "jj".into() }),
        ),
        ("jj folder, jj installed", Err("jj: no such workspace".into()), true, true, Err(SeamError::Broke(broke.into()))),
        ("no jj folder, jj not installed", Err("jj: no such workspace".into()), false, false, Err(SeamError::Broke(broke.into()))),
    ];
    for (name, absent, jj_folder, jj_installed, want) in rows {
        assert_eq!(left_out_only(absent, jj_folder, jj_installed), want, "{name}");
    }
}
