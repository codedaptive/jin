use crate::test_reader::TestReader;
use crate::tracked_manifest::tracked_manifest;
use crate::{Check, Cover, EntryKind, Kind};

/// A case's name, the manifest path, and what `read` returns or the error's message start and end (the whole message
/// when the end is empty).
type Row = (&'static str, &'static str, Result<bool, (&'static str, &'static str)>);

#[test]
fn tracked_manifest_reads_a_tracked_manifest_or_says_to_track_it() {
    let reader = TestReader {
        entries: vec![
            ("crates/app/Cargo.toml".into(), EntryKind::File, b"[package]\nname = \"app\"\n".to_vec()),
            ("crates/bad/Cargo.toml".into(), EntryKind::File, b"[package\n".to_vec()),
        ],
        refused: vec![],
    };
    let check = Check::new("example".into(), "jin.toml".into(), vec![], Kind::Test, Cover::Package(None));
    let rows: [Row; 3] = [
        ("tracked: read handed the manifest", "crates/app/Cargo.toml", Ok(true)),
        (
            "not tracked",
            "crates/gone/Cargo.toml",
            Err(("check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest", "")),
        ),
        ("not valid TOML: read_manifest's error", "crates/bad/Cargo.toml", Err(("crates/bad/Cargo.toml is not valid TOML (", "), so the package cover cannot read it: name the paths in covers, or add them with also"))),
    ];
    let mut failures = Vec::new();
    for (name, manifest, expected) in rows {
        let got = tracked_manifest(&reader, &check, manifest, |table| table.contains_key("package"));
        let ok = match (&got, expected) {
            (Ok(found), Ok(want)) => *found == want,
            (Err(e), Err((whole, ""))) => e.to_string() == whole && !e.is_read_failure() && !e.is_no_package(),
            (Err(e), Err((start, end))) => e.to_string().starts_with(start) && e.to_string().ends_with(end),
            _ => false,
        };
        if !ok {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
