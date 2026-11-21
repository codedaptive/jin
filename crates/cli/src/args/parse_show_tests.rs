use super::parse_show::parse_show;
use super::{ShowArgs, UsageError};

#[test]
fn parse_show_takes_one_receipt_id_and_its_flags() {
    let shown = |receipt: &str, log, json| Ok(ShowArgs { receipt: receipt.to_string(), log, json });
    let usage = |what: &str, fix: &str| Err(UsageError { what: what.to_string(), fix: fix.to_string() });
    let rows: Vec<(&[&str], Result<ShowArgs, UsageError>)> = vec![
        (&["8b21d04c7e11a3f2"], shown("8b21d04c7e11a3f2", false, false)),
        (&["--log", "abc", "--json"], shown("abc", true, true)),
        (&["not/an id!"], shown("not/an id!", false, false)),
        (&[], usage("tn show needs a receipt id", "tn status names each check's receipt")),
        (&["--log"], usage("tn show needs a receipt id", "tn status names each check's receipt")),
        (&["a", "b"], usage("tn show takes one receipt id", "tn show <receipt-id>")),
        (&["a", "--level", "x"], usage("unknown option --level for tn show", "tn help")),
        (&["a", "--tests"], usage("--tests is not in this build of tn", "run without --tests")),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        assert_eq!(parse_show(&words), expected, "words: {words:?}");
    }
}
