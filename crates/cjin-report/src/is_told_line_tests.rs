// codechi:test zut
use crate::is_told_line::is_told_line;

#[test]
fn is_told_line_knows_the_told_line_at_any_count() {
    for (line, expected) in [
        ("Jin was told to stop; it ended 0 runs and launched nothing more.", true),
        ("Jin was told to stop; it ended 1 run and launched nothing more.", true),
        ("Jin was told to stop; it ended 12 runs and launched nothing more.", true),
        ("Jin was told to stop; it ended 0 runs and launched nothing more. Repeat the same command.", true),
        ("Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.", true),
        ("Jin was told to stop; it ended 12 runs and launched nothing more. What finished is not kept. Repeat the same command.", true),
        ("Jin was told to stop; 3 runs ended. Run the same command again to do the work.", false),
        ("Jin was told to stop; it ended some runs and launched nothing more.", false),
        ("the bound passed before the first test could be launched.", false),
        ("", false),
    ] {
        assert_eq!(is_told_line(line), expected, "{line}");
    }
}
