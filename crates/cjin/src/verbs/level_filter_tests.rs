// codechi:test zut
use super::level_filter::level_filter;

#[test]
fn keeps_tests_up_to_the_requested_level() {
    let levels = ["zut", "zit", "rit"].map(String::from);
    for (word, words, expected) in [
        (Some("other"), vec!["zut"], Err("3:--level takes one of jin.toml's levels (zut, zit, rit), not \"other\".")),
        (None, vec!["rit"], Ok(true)),
        (Some("zut"), vec!["zut", "rit"], Ok(true)),
        (Some("zut"), vec!["zit"], Ok(false)),
        (Some("zit"), vec!["zit"], Ok(true)),
        (Some("zit"), vec!["zut"], Ok(true)),
        (Some("rit"), vec!["rit"], Ok(true)),
    ] {
        let words: Vec<_> = words.into_iter().map(String::from).collect();
        let actual = level_filter(&levels, word).map(|keep| keep(&words));
        assert_eq!(actual, expected.map_err(String::from), "{word:?}: {words:?}");
    }
}
