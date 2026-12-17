// codechi:test zut
use super::merged_notes::merged_notes;

const PROTECTED: &str = "protected programs ran untraced; their reads were not observed.";
const SWIFT: &str = "swift: the Swift tests ran untraced; their reads were not observed.";
const COST: &str = "cargo: the build built every test target.";

fn lines(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn merged_notes_says_each_line_once_per_call() {
    let rows: [(&str, Vec<Vec<String>>, Vec<&str>); 5] = [
        ("no runner said anything", vec![vec![], vec![], vec![]], vec![]),
        ("cargo and pytest both met a protected program", vec![lines(&[PROTECTED]), lines(&[PROTECTED]), vec![]], vec![PROTECTED]),
        ("each cause once, in runner order", vec![lines(&[COST, PROTECTED]), lines(&[PROTECTED]), lines(&[SWIFT])], vec![COST, PROTECTED, SWIFT]),
        ("only swift ran", vec![vec![], vec![], lines(&[SWIFT])], vec![SWIFT]),
        ("all three met the same protected program", vec![lines(&[PROTECTED]), lines(&[PROTECTED]), lines(&[PROTECTED, SWIFT])], vec![PROTECTED, SWIFT]),
    ];
    for (case, per_runner, expected) in rows {
        assert_eq!(merged_notes(per_runner), lines(&expected), "{case}");
    }
}
