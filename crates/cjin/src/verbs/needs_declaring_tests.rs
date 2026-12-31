// codechi:test zut
use super::init_listed::Unplaced;
use super::needs_declaring::needs_declaring;

#[test]
fn a_target_folder_needs_declaring_unless_its_one_holder_is_declared() {
    let holder_needs_line = |holder: &String| ["T/Bare.swift", "T/Plain.swift"].contains(&holder.as_str());
    let mut failures = Vec::new();
    for (row, file, holders, expected) in [
        ("a file that is no target folder", "a/test.rs", &[Some("T/Declared.swift")][..], true),
        ("one test, declared holder", "T/", &[Some("T/Declared.swift")], false),
        ("one test, undeclared holder", "T/", &[Some("T/Bare.swift")], true),
        ("two tests, one declared holder", "T/", &[Some("T/Declared.swift"), Some("T/Declared.swift")], false),
        ("two declared holders", "T/", &[Some("T/Declared.swift"), Some("T/Other.swift")], true),
        ("no known holder", "T/", &[None], true),
    ] {
        let tests = holders.iter().enumerate().map(|(i, holder)| (format!("t{i}"), holder.map(String::from))).collect();
        let unplaced: Unplaced = [("T/".to_string(), tests)].into();
        let got = needs_declaring(file, &unplaced, &holder_needs_line);
        if got != expected {
            failures.push(format!("{row}: expected {expected}, got {got}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
