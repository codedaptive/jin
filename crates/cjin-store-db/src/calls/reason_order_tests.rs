// codechi:test zut
use super::reason_order;

#[test]
fn orders_known_reasons_before_unknown_reasons() {
    let mut failed = Vec::new();
    for (joined, expected) in [
        (
            "its time cannot be read; it has no folder; it has no id",
            "it has no id; it has no folder; its time cannot be read",
        ),
        (
            concat!(
                "an unknown reason; its listing cannot be read; its time cannot be read; its id cannot be read; ",
                "what it holds cannot be read; its call cannot be read; its holder cannot be read; ",
                "its commit cannot be read; its last write time cannot be read; it has no last write time; ",
                "its kind cannot be read; it has no kind; its folder cannot be read; it has no folder; ",
                "its start time cannot be read; it has no start time; its process id cannot be read; ",
                "it has no process id; it has no id"
            ),
            concat!(
                "it has no id; it has no process id; its process id cannot be read; it has no start time; ",
                "its start time cannot be read; it has no folder; its folder cannot be read; it has no kind; ",
                "its kind cannot be read; it has no last write time; its last write time cannot be read; ",
                "its commit cannot be read; its holder cannot be read; its call cannot be read; ",
                "what it holds cannot be read; its id cannot be read; its time cannot be read; ",
                "its listing cannot be read; an unknown reason"
            ),
        ),
    ] {
        let actual = reason_order(joined);
        if actual != expected {
            failed.push(format!("{joined:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}
