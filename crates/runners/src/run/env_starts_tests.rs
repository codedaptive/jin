use super::env_starts::env_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_utility_env_starts() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("plain form", "env make go test", 0, Some(1)),
        ("a setting before the utility", "env CGO_ENABLED=0 go test", 0, Some(2)),
        ("settings and flags", "env -i -v A=1 B=2 pytest -q", 0, Some(5)),
        ("grouped flags", "env -iv go test", 0, Some(2)),
        ("valued option, next word", "env -u HOME -P /usr/bin go test", 0, Some(5)),
        ("valued option, attached", "env -uHOME -C/tmp go", 0, Some(3)),
        ("dash alone is -i", "env - PATH=/bin go", 0, Some(3)),
        ("double dash ends options", "env -i -- A=1 go", 0, Some(4)),
        ("env not first", "nice env A=1 go", 1, Some(3)),
        ("split string", "env -S go\\_test", 0, None),
        ("split string grouped", "env -iS go", 0, None),
        ("unknown option", "env -x go", 0, None),
        ("no utility", "env A=1", 0, None),
        ("bare env", "env", 0, None),
        ("valued option missing its value", "env -u", 0, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(env_starts(&words(run), at), expected, "{case}");
    }
}
