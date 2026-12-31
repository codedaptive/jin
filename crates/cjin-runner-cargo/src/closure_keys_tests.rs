// codechi:test zut
use super::closure_keys;
use crate::{compilation::Compilation, key::key};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[test]
fn closure_keys_selects_units_in_order() {
    let units: Vec<Compilation> = [
        ("a", "test", "it", true, true),
        ("a", "lib", "a", false, false),
        ("a", "custom-build", "build-script-build", false, false),
        ("a", "test", "other", true, true),
        ("b", "lib", "b", false, false),
        ("c", "lib", "c", false, false),
    ].into_iter().map(|(package, kind, name, test, executable)| {
        let image = PathBuf::from(format!("/w/target/debug/{package}/{name}"));
        let program = executable.then(|| image.to_string_lossy().into_owned());
        let message = json!({
            "reason": "compiler-artifact", "package_id": format!("path+file:///w/{package}#0.1.0"),
            "target": {"kind": [kind], "name": name}, "profile": {"test": test}, "executable": program,
        });
        Compilation { message, package: package.into(), image, hash: String::new(), fresh: false }
    }).collect();
    let linked: BTreeSet<String> = ["path+file:///w/b#0.1.0".to_string()].into();
    let top = Path::new("/w");
    let target = Path::new("/w/target");
    let cases: [(&str, Option<&BTreeSet<String>>, &[usize]); 2] = [
        ("linked package", Some(&linked), &[0, 1, 2, 4]),
        ("own package only", None, &[0, 1, 2]),
    ];
    let mut failures = Vec::new();
    for (case, links, expected) in cases {
        let keys: Vec<String> = expected.iter().map(|&i| key(&units[i].message, top, target).unwrap()).collect();
        let actual = closure_keys(&units[0].message, &units, links, top, target).unwrap();
        if actual != keys {
            failures.push(format!("{case}: got {actual:?}, expected {keys:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
