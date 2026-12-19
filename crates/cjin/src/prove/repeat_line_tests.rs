use super::{repeat_line::repeat_line, ProveArgs};

#[test]
fn repeat_command() {
    for (words, remaining, total_unknown, expected) in [
        (vec!["--level", "zut"], 2, false, "2 tests are left to run; repeat: cjin prove --level zut"),
        (vec!["--level", "zut", "--full", "--because", "new tool"], 3, false,
            "3 tests are left to run; repeat: cjin prove --level zut --full --because \"new tool\""),
        (vec!["--level", "zut"], 0, true, "how many tests are left to run is not yet known; repeat: cjin prove --level zut"),
        (vec!["--level", "zut"], 0, false, "repeat: cjin prove --level zut"),
    ] {
        let args = ProveArgs { words: words.into_iter().map(String::from).collect(), ..Default::default() };
        let report = cjin_report::Report { remaining, total_unknown, ..Default::default() };
        assert_eq!(repeat_line(&args, &report), expected);
    }
}
