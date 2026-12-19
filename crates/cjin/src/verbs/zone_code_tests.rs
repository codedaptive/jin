// codechi:test zut
use super::zone_code::zone_code;
use std::collections::BTreeSet;

#[test]
fn zone_code_keeps_the_zones_files_that_are_not_test_files() {
    let files = ["hooks/guard.py", "hooks/tests/test_guard.py", "tests/unit/test_shell.py", "tests/unit/test_store.py", "tests/unit/cases.py",
        "landing/store.py"].map(String::from);
    let tests: BTreeSet<String> = ["hooks/tests/test_guard.py", "tests/unit/test_shell.py", "tests/unit/test_store.py"].map(String::from).into();
    let rows: [(&[&str], &[&str]); 4] = [
        (&["hooks"], &["hooks/guard.py"]),
        (&["hooks", "tests/unit/test_shell.py"], &["hooks/guard.py"]),
        (&["hooks", "tests/unit"], &["hooks/guard.py", "tests/unit/cases.py"]),
        (&["tests/unit/test_shell.py"], &[]),
    ];
    for (paths, want) in rows {
        let paths: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
        assert_eq!(zone_code(&paths, &files, &tests), want.iter().map(|f| f.to_string()).collect::<Vec<_>>(), "zone paths {paths:?}");
    }
}
