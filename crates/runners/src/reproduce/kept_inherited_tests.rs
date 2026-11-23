use std::cell::RefCell;
use std::ffi::OsString;

use super::kept_inherited::kept_inherited;

#[test]
fn kept_inherited_reads_only_kept_names() {
    let keep: Vec<OsString> = ["PATH", "LANG"].map(OsString::from).to_vec();
    let rows = [
        ("RUSTC", None, vec![]),
        ("PATH", Some("/usr/bin"), vec!["PATH"]),
        ("LANG", None, vec!["LANG"]),
    ];
    let mut failures = Vec::new();
    for (name, expected, expected_asked) in rows {
        let asked = RefCell::new(Vec::new());
        let lookup = |name: &str| {
            asked.borrow_mut().push(name.to_owned());
            match name {
                "RUSTC" => Some(OsString::from("/opt/x/rustc")),
                "PATH" => Some(OsString::from("/usr/bin")),
                _ => None,
            }
        };
        let actual = kept_inherited(&keep, name, &lookup);
        let asked = asked.into_inner();
        if actual != expected.map(OsString::from) || asked != expected_asked {
            failures.push(format!("{name}: {actual:?} asking {asked:?}, expected {expected:?} asking {expected_asked:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
