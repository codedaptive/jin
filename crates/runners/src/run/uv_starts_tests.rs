use super::uv_starts::uv_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_command_uv_starts() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("uv run plain", "uv run pytest -q", 0, Some(2)),
        ("uv run flag", "uv run --frozen pytest", 0, Some(3)),
        ("uv run valued option", "uv run --with pytest-xdist --python 3.12 pytest", 0, Some(6)),
        ("uv run attached value", "uv run --extra=test pytest", 0, Some(3)),
        ("uv run short valued", "uv run -p 3.12 pytest", 0, Some(4)),
        ("uv run module", "uv run -m pytest", 0, Some(3)),
        ("uv run script path", "uv run --script tools/check.py pytest", 0, Some(3)),
        ("uv run double dash", "uv run --frozen -- pytest", 0, Some(4)),
        ("global option before run", "uv --directory api -q run pytest", 0, Some(5)),
        ("uv tool run", "uv tool run --from pytest pytest", 0, Some(5)),
        ("uvx plain", "uvx pytest", 0, Some(1)),
        ("Windows uvx path", "C:\\x\\uvx.exe pytest", 0, Some(1)),
        ("uvx by path", ".venv/bin/uvx --with x pytest", 0, Some(3)),
        ("uv not first", "env uv run pytest", 1, Some(3)),
        ("uvx valued option run lists not", "uvx --group test pytest", 0, None),
        ("uv run option uvx lists only", "uv run --from pytest pytest", 0, None),
        ("unknown option", "uv run --wat pytest", 0, None),
        ("grouped short options", "uv run -qv pytest", 0, None),
        ("other subcommand", "uv sync pytest", 0, None),
        ("tool without run", "uv tool install pytest", 0, None),
        ("unlisted global option", "uv --preview run pytest", 0, None),
        ("no command", "uv run --frozen", 0, None),
        ("double dash and nothing", "uv run --", 0, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(uv_starts(&words(run), at), expected, "{case}");
    }
}
