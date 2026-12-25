// codechi:test zut
use super::finding_line::finding_line;

#[test]
fn finding_line_names_the_whole_entry() {
    for (finding, expected) in [
        ("x", "finding: x"),
        ("prune not done: store not ready", "finding: prune not done: store not ready"),
    ] {
        assert_eq!(finding_line(finding), expected, "{finding}");
    }
}
