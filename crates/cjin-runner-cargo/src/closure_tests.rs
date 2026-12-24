// codechi:test zut
use super::closure;
use crate::compilation::Compilation;
use serde_json::json;
use std::collections::BTreeSet;
use std::path::PathBuf;

const POOL: [(&str, &str, &str, bool, bool); 9] = [
    ("a", "test", "it", true, true),
    ("a", "lib", "a", false, false),
    ("a", "custom-build", "build-script-build", false, false),
    ("a", "bin", "tool", false, true),
    ("a", "test", "other", true, true),
    ("a", "example", "demo", false, true),
    ("b", "lib", "b", false, false),
    ("b", "custom-build", "build-script-build", false, false),
    ("c", "lib", "c", false, false),
];

fn unit(i: usize) -> Compilation {
    let (package, kind, name, test, executable) = POOL[i];
    let image = PathBuf::from(format!("/w/target/debug/{package}/{name}"));
    let program = executable.then(|| image.to_string_lossy().into_owned());
    let message = json!({
        "reason": "compiler-artifact", "package_id": format!("path+file:///w/{package}#0.1.0"),
        "target": {"kind": [kind], "name": name}, "profile": {"test": test}, "executable": program,
    });
    Compilation { message, package: package.into(), image, hash: String::new(), fresh: false }
}

#[test]
fn closure_holds_every_unit_the_program_is_built_from() {
    let linked: BTreeSet<String> = ["path+file:///w/b#0.1.0".to_string()].into();
    let empty = BTreeSet::new();
    let rows: [(&str, &[usize], Option<&BTreeSet<String>>, &[usize]); 7] = [
        ("own harness alone", &[0], Some(&empty), &[0]),
        ("own lib and build script included", &[0, 1, 2], Some(&empty), &[0, 1, 2]),
        ("own bin included", &[0, 3], Some(&empty), &[0, 3]),
        ("own other harness and example excluded", &[0, 4, 5], Some(&empty), &[0]),
        ("linked package's lib and build script included", &[0, 6, 7], Some(&linked), &[0, 6, 7]),
        ("unlinked package excluded", &[0, 6, 7, 8], Some(&linked), &[0, 6, 7]),
        ("links None gives own package only", &[0, 1, 2, 3, 4, 5, 6, 7, 8], None, &[0, 1, 2, 3]),
    ];
    let mut failures = Vec::new();
    for (case, ids, links, want) in rows {
        let units: Vec<Compilation> = ids.iter().map(|&i| unit(i)).collect();
        let got: Vec<usize> = closure(&units[0].message, &units, links).into_iter().map(|i| ids[i]).collect();
        if got != want {
            failures.push(format!("{case}: got {got:?}, expected {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
