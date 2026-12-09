use super::after_position::after_position;

#[test]
fn after_position_reads_the_text_after_a_leading_go_position() {
    let rows: [(&str, Option<&str>); 7] = [
        ("t_test.go:4:2: missing dependency", Some("missing dependency")),
        ("broken/b.go:3:23: cannot use x", Some("cannot use x")),
        ("\tcopy.go:9:9: git fetch note", None),
        ("    t_test.go:9: want 2, got 3", None),
        ("t_test.go:x:2: y", None),
        ("notes.txt:4:2: y", None),
        ("my file.go:4:2: y", None),
    ];
    for (line, expected) in rows {
        assert_eq!(after_position(line), expected, "line {line:?}");
    }
}
