use super::launched_at::launched_at;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn reads_each_launcher_by_its_name() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("env", "env A=1 go test", 0, Some(2)),
        ("python by path", "/usr/bin/python3 -m pytest", 0, Some(2)),
        ("uv", "uv run pytest", 0, Some(2)),
        ("Windows uv", "uv.exe run pytest", 0, Some(2)),
        ("Windows npx path", "C:\\x\\npx.cmd vitest run", 0, Some(1)),
        ("uvx", "uvx pytest", 0, Some(1)),
        ("pipx", "pipx run pytest", 0, Some(2)),
        ("rustup", "rustup run stable cargo test", 0, Some(3)),
        ("xcrun", "xcrun swift test", 0, Some(1)),
        ("npx", "npx vitest run", 0, Some(1)),
        ("npm", "npm exec -- vitest", 0, Some(3)),
        ("pnpm", "pnpm exec vitest", 0, Some(2)),
        ("pnpx", "pnpx vitest", 0, Some(1)),
        ("node", "node node_modules/.bin/vitest run", 0, Some(1)),
        ("not first", "env uv run pytest", 1, Some(3)),
        ("yarn", "yarn vitest", 0, Some(1)),
        ("bun", "bun x vitest", 0, Some(2)),
        ("bunx", "bunx vitest", 0, Some(1)),
        ("poetry", "poetry run pytest", 0, Some(2)),
        ("pipenv", "pipenv run pytest", 0, Some(2)),
        ("pdm", "pdm run pytest", 0, Some(2)),
        ("hatch", "hatch run pytest", 0, Some(2)),
        ("rye", "rye run pytest", 0, Some(2)),
        ("a launcher with no reader", "nox -s tests", 0, None),
        ("not a launcher", "make go test", 0, None),
        ("past the end", "env", 1, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(launched_at(&words(run), at), expected, "{case}");
    }
}
