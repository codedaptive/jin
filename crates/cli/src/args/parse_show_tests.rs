use super::parse_show::parse_show;
use super::{ShowArgs, UsageError};

#[test]
fn parse_show_takes_one_receipt_id_and_its_flags() {
    let shown = |target: &str, log, json, tests| Ok(ShowArgs { target: target.to_string(), log, json, tests, anywhere: false });
    let anywhere = |target: &str| Ok(ShowArgs { target: target.to_string(), anywhere: true, ..ShowArgs::default() });
    let usage = |what: &str, fix: &str| Err(UsageError { what: what.to_string(), fix: fix.to_string() });
    let rows: Vec<(&[&str], Result<ShowArgs, UsageError>)> = vec![
        (&["8b21d04c7e11a3f2"], shown("8b21d04c7e11a3f2", false, false, false)),
        (&["--log", "abc", "--json"], shown("abc", true, true, false)),
        (&["not/an id!"], shown("not/an id!", false, false, false)),
        (&["a", "--tests"], shown("a", false, false, true)),
        (&["--anywhere", "demo"], anywhere("demo")),
        (&["a", "--here"], usage("unknown option --here for ccjin show", "ccjin help")),
        (&[], usage("ccjin show needs a receipt id or a check", "ccjin status names each check's receipt")),
        (&["--log", "--tests"], usage("ccjin show needs a receipt id or a check", "ccjin status names each check's receipt")),
        (&["a", "b"], usage("ccjin show takes one receipt id or check", "ccjin show <receipt-id or check>")),
        (&["a", "b", "--log", "--tests"], usage("ccjin show takes one receipt id or check", "ccjin show <receipt-id or check>")),
        (&["a", "--log", "--tests"], usage("--log and --tests cannot be combined", "ccjin show <receipt-id or check> --tests")),
        (&["a", "--level", "x"], usage("unknown option --level for ccjin show", "ccjin help")),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        assert_eq!(parse_show(&words), expected, "words: {words:?}");
    }
}
