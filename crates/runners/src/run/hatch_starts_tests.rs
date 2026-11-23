// hatch 1.18.2: rows from the help output quoted in hatch_starts.rs.
use super::hatch_starts::hatch_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_hatch_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("hatch run pytest", 0, Some(2)),
        ("hatch -e test run pytest", 0, Some(4)),
        ("hatch run +py=3.12 pytest", 0, Some(3)),
        ("hatch run -version=9000 pytest", 0, Some(3)),
        ("hatch run test:pytest", 0, None),
        ("hatch run --help", 0, None),
        ("hatch run", 0, None),
        ("hatch test", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(hatch_starts(&words(run), at), expected, "{run}");
    }
}
