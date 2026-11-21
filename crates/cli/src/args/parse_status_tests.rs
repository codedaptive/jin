use super::parse_status::parse_status;
use super::StatusArgs;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn no_words_select_every_check() {
    assert_eq!(parse_status(&[]), Ok(StatusArgs::default()));
}

#[test]
fn the_last_level_given_wins() {
    let expected = StatusArgs { level: Some("b".to_string()), ..StatusArgs::default() };
    assert_eq!(parse_status(&strings(&["--level", "a", "--level=b"])), Ok(expected));
}

#[test]
fn double_dash_is_an_unknown_option() {
    let err = parse_status(&strings(&["--", "make"])).map_err(|e| e.what);
    assert_eq!(err, Err("unknown option -- for tn status".to_string()));
}
