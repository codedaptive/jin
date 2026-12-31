// codechi:test zut
use crate::history_cutoff;

#[test]
fn smaller_of_the_values_present() {
    for (name, oldest_kept, pruning, expected) in [
        ("both absent", None, None, None),
        ("only oldest kept", Some(5), None, Some(5)),
        ("only pruning", None, Some(7), Some(7)),
        ("oldest kept earlier", Some(5), Some(7), Some(5)),
        ("pruning earlier", Some(9), Some(7), Some(7)),
    ] {
        assert_eq!(history_cutoff(oldest_kept, pruning), expected, "{name}");
    }
}
