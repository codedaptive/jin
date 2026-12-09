use super::parse_run::parse_run;
use super::RunArgs;

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

#[test]
fn no_words_select_every_check() {
    assert_eq!(parse_run(&[]), Ok(RunArgs::default()));
}

#[test]
fn a_command_after_double_dash_keeps_its_own_options() {
    let expected = RunArgs { adhoc: Some(strings(&["pytest", "-x", "--level", "1"])), ..RunArgs::default() };
    assert_eq!(parse_run(&strings(&["--", "pytest", "-x", "--level", "1"])), Ok(expected));
}

#[test]
fn flags_after_selectors_still_count() {
    let expected = RunArgs { selectors: strings(&["unit"]), live: true, failed: true, ..RunArgs::default() };
    assert_eq!(parse_run(&strings(&["unit", "--live", "--failed"])), Ok(expected));
}

#[test]
fn double_dash_with_nothing_after_is_refused_even_after_a_selector() {
    let err = parse_run(&strings(&["unit", "--"])).map(|_| ()).map_err(|e| e.what);
    assert_eq!(err, Err("ccjin run -- needs a command".to_string()));
}

#[test]
fn anywhere_and_flaky_ok_are_set_and_here_changes_nothing() {
    let unit = || strings(&["unit"]);
    let rows: [(&[&str], RunArgs); 5] = [
        (&["--anywhere"], RunArgs { anywhere: true, ..RunArgs::default() }),
        (&["unit", "--flaky-ok"], RunArgs { selectors: unit(), flaky_ok: true, ..RunArgs::default() }),
        (&["--here"], RunArgs::default()),
        (&["unit", "--here"], RunArgs { selectors: unit(), ..RunArgs::default() }),
        (
            &["--flaky-ok", "--here", "unit", "--anywhere"],
            RunArgs { selectors: unit(), anywhere: true, flaky_ok: true, ..RunArgs::default() },
        ),
    ];
    for (words, expected) in rows {
        assert_eq!(parse_run(&strings(words)), Ok(expected), "{words:?}");
    }
}
