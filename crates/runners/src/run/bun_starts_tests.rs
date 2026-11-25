// bun 1.4.5: rows from the help output and the live runs quoted in bun_starts.rs.
use super::bun_starts::bun_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_word_bun_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("bunx vitest run", 0, Some(1)),
        ("bunx.exe vitest", 0, Some(1)),
        ("bunx --bun vitest", 0, Some(2)),
        ("bunx -p vitest vitest run", 0, Some(3)),
        ("bunx --cwd=app vitest", 0, Some(2)),
        ("bun x vitest", 0, Some(2)),
        ("bun x --no-install vitest", 0, Some(3)),
        ("bun vitest", 0, None),
        ("bun run vitest", 0, None),
        ("bun test", 0, None),
        ("bun --bun x vitest", 0, None),
        ("bunx", 0, None),
        ("bunx --unknown vitest", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(bun_starts(&words(run), at), expected, "{run}");
    }
}
