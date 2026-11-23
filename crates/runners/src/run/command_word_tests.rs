use super::command_word::command_word;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_first_word_past_the_options() {
    let flags = &["-q"];
    let valued = &["-c"];
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("a plain word", "tool run pytest", 1, Some(1)),
        ("a flag skipped", "tool -q run", 1, Some(2)),
        ("a valued option skipped with its value", "tool -c x.toml run", 1, Some(3)),
        ("name=value", "tool -c=x.toml run", 1, Some(2)),
        ("an unlisted option", "tool --other run", 1, None),
        ("the run's end", "tool -q", 1, None),
    ];
    for (case, run, from, expected) in rows {
        assert_eq!(command_word(&words(run), from, flags, valued), expected, "{case}");
    }
}
