use super::moot_day_line;

#[test]
fn moot_day_line_is_the_date_a_tab_and_the_top() {
    let rows = [
        ("2024-01-01", 1_704_067_200, "/work/demo", "2024-01-01\t/work/demo"),
        ("the epoch", 0, "/r", "1970-01-01\t/r"),
        ("a top with a space", 1_703_548_800, "/home/a b/repo", "2023-12-26\t/home/a b/repo"),
    ];
    for (name, day, top, line) in rows {
        assert_eq!(moot_day_line(day, top), line, "row: {name}");
    }
}
