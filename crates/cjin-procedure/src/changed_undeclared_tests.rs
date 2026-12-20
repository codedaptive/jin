// codechi:test zut
use crate::cases::FileKind::{Declared, Product, Undeclared, Untold};
use crate::changed_undeclared::changed_undeclared;
use crate::scope::Changed;

#[test]
fn only_changed_undeclared_test_files() {
    let changed = Changed { files: vec!["check.py".into()], ..Changed::default() };
    for (kind, file, expected) in [
        (Undeclared, "check.py", true),
        (Undeclared, "other.py", false),
        (Declared, "check.py", false),
        (Product, "check.py", false),
        (Untold, "check.py", false),
    ] {
        assert_eq!(changed_undeclared(kind, file, Some(&changed)), expected, "{file}");
    }
}
