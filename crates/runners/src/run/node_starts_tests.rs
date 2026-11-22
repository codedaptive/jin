use super::node_starts::node_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_the_script_node_starts() {
    let rows: Vec<(&str, usize, Option<usize>)> = vec![
        ("node node_modules/.bin/vitest run", 0, Some(1)),
        ("node -r ts-node/register test.js", 0, Some(3)),
        ("node --require=ts-node/register test.js", 0, Some(2)),
        ("node --import tsx node_modules/.bin/vitest", 0, Some(3)),
        ("node --loader ./l.mjs --enable-source-maps app.js", 0, Some(4)),
        ("node --no-warnings -- vitest run", 0, Some(3)),
        ("env CI=1 node vitest.mjs", 2, Some(3)),
        ("node -e console.log(1)", 0, None),
        ("node --eval=x", 0, None),
        ("node -p 1", 0, None),
        ("node --print 1", 0, None),
        ("node - vitest", 0, None),
        ("node --test test/", 0, None),
        ("node --run test", 0, None),
        ("node inspect script.js", 0, None),
        ("node --inspect script.js", 0, None),
        ("node --max-old-space-size=4096 vitest.mjs", 0, None),
        ("node --enable-source-maps", 0, None),
    ];
    for (run, at, expected) in rows {
        assert_eq!(node_starts(&words(run), at), expected, "{run}");
    }
}
