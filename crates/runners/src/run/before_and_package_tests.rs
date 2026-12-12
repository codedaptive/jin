use std::borrow::Cow;
use std::path::Path;

use checks::{Check, Cover, Kind};

use receipts::{CoverEntry, EntryContent};

use super::before_and_package::before_and_package;
use crate::cover::CoveredCode;

const MISSING_ROOT: &str = "/nonexistent/jin-before-and-package";

#[test]
fn before_and_package_reads_nothing_given_both_and_resolves_without_a_package() {
    let mut check =
        Check::new("example".into(), "jin.toml".into(), vec!["true".into()], Kind::Test, Cover::Package(None));
    check.runner = Some("cargo".into());
    let before = CoveredCode { entries: Vec::new(), hash: "before-hash".into() };
    let package = vec!["app".to_string(), "Cargo.lock".to_string()];
    let root = Path::new(MISSING_ROOT);

    match before_and_package(&check, root, Some(&before), Some(&package)) {
        Ok((Cow::Borrowed(got_before), Cow::Borrowed(got_package), cover)) => {
            assert_eq!(cover, check);
            assert_eq!(got_before, &CoveredCode { entries: Vec::new(), hash: "before-hash".into() });
            assert_eq!(got_package, ["app".to_string(), "Cargo.lock".to_string()]);
        }
        other => panic!("given both: expected both borrowed, got {other:?}"),
    }
    let resolved = before_and_package(&check, root, Some(&before), None);
    assert!(resolved.is_err(), "given no package: expected an error resolving it, got {resolved:?}");

    check.cover = Cover::Paths(vec!["src".into()]);
    let entries = ["install.sh", "src/a.rs"].map(|path| CoverEntry {
        path: path.into(),
        content: EntryContent::File { executable: false, bytes: vec![], id: None },
    });
    let before = CoveredCode { entries: entries.into(), hash: "src-hash".into() };
    let (code, _, cover) = before_and_package(&check, root, Some(&before), Some(&[])).unwrap();
    assert!(matches!(code, Cow::Borrowed(_)));
    assert_eq!(code.hash, "src-hash");
    assert_eq!(cover, check);
}
