// codechi:test zut
use crate::trace::linux::kill_wait_line::kill_wait_line;

#[test]
fn kill_wait_line_names_the_ids_sorted_and_counts_past_five() {
    let cases: [(&str, &[i32], &str); 3] = [
        ("one process", &[4242], "ccjin: waiting for process 4242 to end after kill"),
        ("three, unsorted", &[13, 11, 12], "ccjin: waiting for processes 11, 12, 13 to end after kill"),
        (
            "seven, past the cap",
            &[7, 6, 5, 4, 3, 2, 1],
            "ccjin: waiting for processes 1, 2, 3, 4, 5 and 2 more to end after kill",
        ),
    ];
    for (name, pids, expected) in cases {
        assert_eq!(kill_wait_line(pids), expected, "{name}");
    }
}
