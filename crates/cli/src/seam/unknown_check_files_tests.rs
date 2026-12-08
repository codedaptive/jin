use super::unknown_check_files::unknown_check_files;
use runners::Absence;

type Listing = Result<Vec<(String, Absence)>, String>;

#[test]
fn unknown_check_files_names_missing_check_files_only_when_the_listing_fails() {
    let missing = ["src/a.rs".to_string(), "out/jin.toml".to_string()];
    let problem = checks::Problem {
        file: "out/jin.toml".into(),
        line: 1,
        col: 1,
        what: "ccjin could not check this check file: it is not on disk and the paths this folder leaves out cannot \
               be listed, so it cannot be told left out from deleted: jj cannot run"
            .into(),
        fix: "make the listing work (in a jj folder, where jj runs), then run again".into(),
    };
    let listed: Listing = Ok(vec![("out/jin.toml".into(), Absence::LeftOut)]);
    let failed: Listing = Err("jj cannot run".into());
    let rows: [(&str, &Listing, &[String], Vec<checks::Problem>); 3] = [
        ("listing made", &listed, &missing, vec![]),
        ("listing failed, a check file missing", &failed, &missing, vec![problem]),
        ("listing failed, no check file missing", &failed, &missing[..1], vec![]),
    ];
    let failures: Vec<&str> = rows
        .iter()
        .filter(|(_, absent, not_checked_out, want)| unknown_check_files(absent, not_checked_out) != *want)
        .map(|(name, ..)| *name)
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}
