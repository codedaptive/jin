use super::pnpm_starts::pnpm_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_pnpm_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("pnpm exec vitest run", 0, Some(2)),
        ("pnpm -r exec vitest", 0, Some(3)),
        ("pnpm --filter web exec vitest", 0, Some(4)),
        ("pnpm -C app exec jest", 0, Some(4)),
        ("pnpm dlx vitest run", 0, Some(2)),
        ("pnpm dlx --package=foo bar", 0, Some(3)),
        ("pnpm dlx --allow-build esbuild vitest", 0, Some(4)),
        ("pnpx vitest run", 0, Some(1)),
        ("pnpx.cmd vitest", 0, Some(1)),
        ("/opt/bin/pnpx --package foo bar", 0, Some(3)),
        ("env CI=1 pnpm exec vitest", 2, Some(4)),
        ("pnpm vitest", 0, None),
        ("pnpm run test", 0, None),
        ("pnpm test", 0, None),
        ("pnpm -c exec vitest", 0, None),
        ("pnpm exec --help", 0, None),
        ("pnpm dlx -c eslint", 0, None),
        ("pnpx --shell-mode eslint", 0, None),
        ("pnpm exec", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(pnpm_starts(&words(run), at), expected, "{run}");
    }
}
