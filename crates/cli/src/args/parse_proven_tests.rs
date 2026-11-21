use super::parse_proven::parse_proven;
use super::ProvenArgs;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn one_commit_alone() {
    let expected = ProvenArgs { commit: "HEAD~1".to_string(), json: false, sealed: false };
    assert_eq!(parse_proven(&strings(&["HEAD~1"])), Ok(expected));
}

#[test]
fn level_is_not_an_option_of_proven() {
    let err = parse_proven(&strings(&["HEAD", "--level", "x"])).map_err(|e| e.what);
    assert_eq!(err, Err("unknown option --level for tn proven".to_string()));
}

#[test]
fn three_commits_are_refused() {
    let err = parse_proven(&strings(&["a", "b", "c"])).map_err(|e| (e.what, e.fix));
    assert_eq!(err, Err(("tn proven takes one commit".to_string(), "tn proven <commit>".to_string())));
}
