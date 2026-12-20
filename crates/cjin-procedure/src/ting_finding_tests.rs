use crate::ting_finding::ting_finding;

#[test]
fn identifies_ting_findings() {
    for (line, expected) in [
        ("Ting cannot yet tell whether the change reaches a zone's public interface.", true),
        ("Ting: ", true),
        ("Ting: x", true),
        ("listing failed", false),
    ] {
        assert_eq!(ting_finding(line), expected, "{line}");
    }
}
