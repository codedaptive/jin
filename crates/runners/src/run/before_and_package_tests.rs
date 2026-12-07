use std::borrow::Cow;
use std::path::Path;

use checks::{Check, Cover, Kind};

use super::before_and_package::before_and_package;
use crate::cover::CoveredCode;

/// A root that does not exist, so any read at it would fail.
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
        Ok((Cow::Borrowed(got_before), Cow::Borrowed(got_package))) => {
            assert_eq!(got_before, &CoveredCode { entries: Vec::new(), hash: "before-hash".into() });
            assert_eq!(got_package, ["app".to_string(), "Cargo.lock".to_string()]);
        }
        other => panic!("given both: expected both borrowed, got {other:?}"),
    }
    let resolved = before_and_package(&check, root, Some(&before), None);
    assert!(resolved.is_err(), "given no package: expected an error resolving it, got {resolved:?}");
}
