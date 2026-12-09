use super::node_vitest_at::node_vitest_at;

#[test]
fn finds_the_vitest_word_node_starts() {
    let rows: [(&str, Option<usize>); 3] = [
        ("node node_modules/.bin/vitest run", Some(1)),
        ("node --experimental-vm-modules node_modules/.bin/vitest", Some(2)),
        ("node scripts/test.js run", None),
    ];
    let mut failures = Vec::new();
    for (run, expected) in rows {
        let words: Vec<String> = run.split_whitespace().map(str::to_string).collect();
        let at = node_vitest_at(&words);
        if at != expected {
            failures.push(format!("{run}: {at:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
