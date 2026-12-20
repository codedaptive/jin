// codechi:test zut
use super::call_notes::call_notes;

type Row<'a> = (&'a str, [Vec<&'a str>; 3], Option<&'a str>, Vec<&'a str>);

#[test]
fn call_notes_keeps_each_line_at_its_first_position() {
    let rows: [Row; 5] = [
        ("pytest last", [vec!["cargo"], vec!["swift"], vec!["pytest"]], None, vec!["cargo", "swift", "pytest"]),
        ("shared cause", [vec!["shared"], vec!["swift"], vec!["shared"]], None, vec!["shared", "swift"]),
        ("protected last", [vec![], vec![], vec!["pytest"]], Some("protected"), vec!["pytest", "protected"]),
        ("already said", [vec!["protected"], vec!["swift"], vec![]], Some("protected"), vec!["protected", "swift"]),
        ("none", [vec![], vec![], vec![]], None, vec![]),
    ];
    for (name, runners, protected, expected) in rows {
        let lines = runners.map(|lines| lines.into_iter().map(String::from).collect());
        assert_eq!(call_notes(lines, protected.map(String::from)), expected, "{name}");
    }
}
