// The subcommand each reader's header names: `x` for bun (bun_starts.rs), `run` for the other six.
use super::launcher_row::launcher_row;

#[test]
fn finds_the_launcher_row() {
    let rows: Vec<(&str, Option<&str>)> = vec![
        ("yarn", Some("run")),
        ("bun", Some("x")),
        ("poetry", Some("run")),
        ("pipenv", Some("run")),
        ("pdm", Some("run")),
        ("hatch", Some("run")),
        ("rye", Some("run")),
        ("npm", None),
        ("", None),
    ];
    for (program, expected) in rows {
        assert_eq!(launcher_row(program).map(|row| row.subcommand), expected, "{program}");
    }
}
