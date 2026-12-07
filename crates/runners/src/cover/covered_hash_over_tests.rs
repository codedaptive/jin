use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::covered_hash_over::covered_hash_over;

fn file(path: &str, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) }
}

#[test]
fn covered_hash_over_hashes_the_given_package_paths() {
    let check = cover_check(Cover::Package(Some("app".into())), None);
    let tree = |app: &[u8], other: &[u8]| [file("app/lib.rs", app), file("other/lib.rs", other)];
    let app_only = ["app".to_owned()];
    assert_eq!(
        covered_hash_over(&tree(b"a", b"o"), &check, &app_only),
        code_hash(&[file("app/lib.rs", b"a")], &CoverRules::default()),
    );
    let rows: [(&str, &[String], [CoverEntry; 2], bool); 4] = [
        ("outside the given paths", &app_only, tree(b"a", b"O"), true),
        ("inside the given paths", &app_only, tree(b"A", b"o"), false),
        ("other given instead", &["other".to_owned()], tree(b"a", b"o"), false),
        ("nothing given", &[], tree(b"a", b"o"), false),
    ];
    let base = covered_hash_over(&tree(b"a", b"o"), &check, &app_only);
    let failures: Vec<&str> = rows
        .iter()
        .filter(|(_, package, entries, same)| (covered_hash_over(entries, &check, package) == base) != *same)
        .map(|row| row.0)
        .collect();
    assert!(failures.is_empty(), "{failures:?}");
}
