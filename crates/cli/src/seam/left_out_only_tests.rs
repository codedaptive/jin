use super::left_out_only::left_out_only;
use super::SeamError;
use runners::Absence;

/// A row: its name, the listing, whether jj is missing in a jj folder, and the answer.
type Row = (&'static str, Result<Vec<(String, Absence)>, String>, bool, Result<Vec<String>, SeamError>);

#[test]
fn left_out_only_keeps_left_out_paths_or_names_why_the_listing_stopped() {
    let broke = "the paths this folder leaves out cannot be listed: jj: no such workspace";
    let rows: [Row; 4] = [
        (
            "mixed left out and deleted keeps left out in order",
            Ok(vec![
                ("b/x.rs".into(), Absence::LeftOut),
                ("a/gone.rs".into(), Absence::Deleted),
                ("a/y.rs".into(), Absence::LeftOut),
            ]),
            false,
            Ok(vec!["b/x.rs".into(), "a/y.rs".into()]),
        ),
        ("empty listing gives none", Ok(vec![]), true, Ok(vec![])),
        (
            "jj missing is not available",
            Err("jj: no such workspace".into()),
            true,
            Err(SeamError::NotAvailable { tool: "jj".into() }),
        ),
        (
            "listing error, jj not missing, is broken",
            Err("jj: no such workspace".into()),
            false,
            Err(SeamError::Broke(broke.into())),
        ),
    ];
    for (name, absent, jj_missing, want) in rows {
        assert_eq!(left_out_only(absent, jj_missing), want, "{name}");
    }
}
