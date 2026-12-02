use super::check_base::check_base;
use super::check_report_from_check_tests::check;
use crate::report::CheckReport;
use checks::{Cover, Kind};

// kind, cover, level, then the kind word and covers the report must carry.
type Row<'a> = (Kind, Cover, Option<&'a str>, &'a str, &'a [&'a str]);

#[test]
fn check_base_copies_the_declaration() {
    let paths = Cover::Paths(vec!["a".to_string(), "b".to_string()]);
    let rows: [Row; 7] = [
        (Kind::Test, Cover::Repository, None, "test", &[]),
        (Kind::Command, Cover::Repository, Some("unit"), "command", &[]),
        (Kind::Drive, Cover::Repository, None, "drive", &[]),
        (Kind::Measure, Cover::Repository, None, "measure", &[]),
        (Kind::Model, Cover::Repository, None, "model", &[]),
        (Kind::Test, paths, Some("integration"), "test", &["a", "b"]),
        (Kind::Test, Cover::Package(Some("p".to_string())), None, "test", &[]),
    ];
    for (kind, cover, level, word, covers) in rows {
        let c = checks::Check { kind, cover, level: level.map(str::to_string), ..check("demo", &["make"], &["cc"]) };
        let want = CheckReport {
            id: "demo".to_string(),
            kind: word.to_string(),
            level: level.map(str::to_string),
            covers: covers.iter().map(|p| (*p).to_string()).collect(),
            ..CheckReport::default()
        };
        assert_eq!(check_base(&c), want, "{kind:?} {:?}", c.cover);
    }
}
