use super::days_to_file;

// (case, record of runs, top, filed days, now, expected days)
type Row<'a> = (&'a str, &'a str, &'a str, &'a str, u64, Vec<u64>);

/// 2024-01-02T01:23:20Z.
const NOW: u64 = 1_704_158_600;

/// Lines of the record of runs: three days of `/r` inside the week before NOW, and lines that must not count.
const LOG: &str = concat!(
    "{\"time\":\"2024-01-01T12:00:00Z\",\"top\":\"/r\",\"checks\":[]}\n",
    "{\"time\":\"2023-12-30T00:00:00Z\",\"top\":\"/r\",\"checks\":[]}\n",
    "{\"time\":\"2023-12-31T05:00:00Z\",\"top\":\"/other\",\"checks\":[]}\n",
    "{\"time\":\"2024-01-02T00:00:00Z\",\"top\":\"/r\",\"checks\":[]}\n",
    "{\"time\":\"2023-12-25T23:59:59Z\",\"top\":\"/r\",\"checks\":[]}\n",
    "not json\n",
    "{\"time\":\"yesterday\",\"top\":\"/r\",\"checks\":[]}\n",
    "{\"time\":\"2023-12-26T00:00:00Z\",\"top\":\"/r\",\"checks\":[]}\n",
);

#[test]
fn days_to_file_are_the_last_weeks_days_with_lines_not_yet_filed() {
    // 2023-12-26, 2023-12-30 and 2024-01-01 at 00:00:00Z.
    let (dec26, dec30, jan1) = (1_703_548_800, 1_703_894_400, 1_704_067_200);
    let rows: Vec<Row> = vec![
        ("none filed, oldest first", LOG, "/r", "", NOW, vec![dec26, dec30, jan1]),
        ("a filed day is left out", LOG, "/r", "2023-12-31\t/r\n2024-01-01\t/r\n", NOW, vec![dec26, dec30]),
        ("another top's filed day does not count", LOG, "/r", "2024-01-01\t/other\n", NOW, vec![dec26, dec30, jan1]),
        ("another top's lines", LOG, "/other", "", NOW, vec![1_703_980_800]),
        ("no record", "", "/r", "", NOW, vec![]),
        ("no days before the epoch's first", LOG, "/r", "", 100, vec![]),
    ];
    for (name, log, top, filed, now, days) in rows {
        assert_eq!(days_to_file(log, top, filed, now), days, "row: {name}");
    }
}
