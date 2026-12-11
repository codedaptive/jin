use super::day_summary;

/// 2024-01-01T00:00:00Z.
const DAY: u64 = 1_704_067_200;

const LOG: &str = concat!(
    "{\"time\":\"2024-01-01T10:00:00Z\",\"top\":\"/r\",\"folder\":\"/r\",\"checks\":[",
    "{\"id\":\"u\",\"receipt\":\"r1\",\"answered\":false,\"verdict\":\"failed\",\"started_ms\":0,",
    "\"wall_seconds\":2.0},",
    "{\"id\":\"v\",\"receipt\":\"r2\",\"answered\":true,\"verdict\":\"proven\",\"started_ms\":0,",
    "\"wall_seconds\":4.0}]}\n",
    "{\"time\":\"2024-01-01T11:00:00Z\",\"top\":\"/r\",\"folder\":\"/r\",\"checks\":[",
    "{\"id\":\"u\",\"receipt\":\"r3\",\"answered\":false,\"verdict\":\"flaky\",\"started_ms\":10000,",
    "\"wall_seconds\":3.0}]}\n",
    "{\"time\":\"2024-01-01T12:00:00Z\",\"top\":\"/other\",\"folder\":\"/other\",",
    "\"checks\":[",
    "{\"id\":\"w\",\"receipt\":\"r9\",\"answered\":false,\"verdict\":\"broken\",\"started_ms\":0,",
    "\"wall_seconds\":100.0}]}\n",
    "{\"time\":\"2024-01-02T00:00:00Z\",\"top\":\"/r\",\"folder\":\"/r\",\"checks\":[",
    "{\"id\":\"u\",\"receipt\":\"r4\",\"answered\":false,\"verdict\":\"failed\",\"started_ms\":0,",
    "\"wall_seconds\":50.0}]}\n",
);

#[test]
fn day_summary_counts_one_repositorys_day() {
    let rows = [
        (
            "the day's lines of this top alone",
            LOG,
            "/r",
            "day 2024-01-01\ncalls 2\nchecks run 2\nchecks answered from a receipt 1 (33%)\nseconds running 5\n\
             seconds saved 4\nmost failed: u 1\nmost flaky: u 1\nmost broken: none",
        ),
        (
            "another top",
            LOG,
            "/other",
            "day 2024-01-01\ncalls 1\nchecks run 1\nchecks answered from a receipt 0 (0%)\nseconds running 100\n\
             seconds saved 0\nmost failed: none\nmost flaky: none\nmost broken: w 1",
        ),
        (
            "answer seen before this day still counts within it",
            concat!(
                "{\"time\":\"2023-12-31T23:59:59Z\",\"top\":\"/r\",\"folder\":\"/r\",\"checks\":[",
                "{\"id\":\"u\",\"receipt\":\"r1\",\"answered\":true,\"verdict\":\"proven\",",
                "\"started_ms\":0,\"wall_seconds\":4.0}]}\n",
                "{\"time\":\"2024-01-01T00:00:00Z\",\"top\":\"/r\",\"folder\":\"/r\",\"checks\":[",
                "{\"id\":\"u\",\"receipt\":\"r1\",\"answered\":true,\"verdict\":\"proven\",",
                "\"started_ms\":0,\"wall_seconds\":4.0}]}\n",
            ),
            "/r",
            "day 2024-01-01\ncalls 1\nchecks run 0\nchecks answered from a receipt 1 (100%)\nseconds running 0\n\
             seconds saved 4\nmost failed: none\nmost flaky: none\nmost broken: none",
        ),
        (
            "no record",
            "",
            "/r",
            "day 2024-01-01\ncalls 0\nchecks run 0\nchecks answered from a receipt 0 (0%)\nseconds running 0\n\
             seconds saved 0\nmost failed: none\nmost flaky: none\nmost broken: none",
        ),
    ];
    for (name, log, top, summary) in rows {
        assert_eq!(day_summary(log, top, DAY), summary, "row: {name}");
    }
}
