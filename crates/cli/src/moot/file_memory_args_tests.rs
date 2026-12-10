use super::file_memory_args;

#[test]
fn file_memory_args_name_the_location_kind_and_time() {
    let rows = [
        ("a summary at its day's start", "demo", "ccjin summary of 2024-01-01 in demo", "day 2024-01-01", 1_704_067_200,
         "ccjin/demo", "2024-01-01T00:00:00Z"),
        ("events at the call's start", "jin", "ccjin events: 1 in jin", "unit (fast): broken", 1_704_157_265,
         "ccjin/jin", "2024-01-02T01:01:05Z"),
    ];
    for (name, repo, subject, content, time, location, event_time) in rows {
        assert_eq!(
            file_memory_args(repo, subject, content, time),
            [
                "query", "file_memory", "--location", location, "--subject", subject, "--content", content, "--kind",
                "prose", "--exportability", "private", "--event_time", event_time,
            ],
            "row: {name}"
        );
    }
}
