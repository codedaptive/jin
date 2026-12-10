use super::moot_paused;

/// 2024-01-02T00:00:00Z.
const NOW: u64 = 1_704_153_600;

#[test]
fn moot_paused_reads_the_last_pause_end() {
    let rows: [(&str, Option<&str>, bool); 8] = [
        ("no file", None, false),
        ("an end after now", Some("2024-01-02T01:00:00Z\n"), true),
        ("an end before now", Some("2024-01-01T23:00:00Z\n"), false),
        ("an end at now is over", Some("2024-01-02T00:00:00Z"), false),
        ("the last line decides: over", Some("2024-01-02T01:00:00Z\n2024-01-01T23:00:00Z\n"), false),
        ("empty lines after the last are skipped", Some("2024-01-01T23:00:00Z\n2024-01-02T01:00:00Z\n\n"), true),
        ("a line that does not read", Some("soon\n"), false),
        ("a last line that does not read", Some("2024-01-02T01:00:00Z\nsoon\n"), false),
    ];
    for (name, text, paused) in rows {
        assert_eq!(moot_paused(text, NOW), paused, "row: {name}");
    }
}
