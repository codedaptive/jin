use super::cargo_name_words::cargo_name_words;

#[test]
fn cargo_name_words_returns_original_indexes_excluding_option_values() {
    let rows = [
        ("cargo test --lib integration::", 0, Some(vec![3])),
        ("cargo test --manifest-path Cargo.toml --lib", 0, Some(vec![])),
        ("rustup run stable cargo test x", 3, Some(vec![5])),
        ("cargo +nightly test -p adder name", 0, Some(vec![5])),
        ("cargo test --features=f name", 0, Some(vec![3])),
        ("cargo test -padder -j4 -Ffoo -Zx a b", 0, Some(vec![6, 7])),
        ("cargo test --weird x", 0, None),
        ("cargo nextest run --lib a::", 0, Some(vec![4])),
        ("cargo nextest run --weird=x", 0, None),
        ("cargo test -p", 0, None),
        ("cargo", 0, None),
    ];
    let wrong: Vec<_> = rows
        .into_iter()
        .filter_map(|(run, cargo_at, expected)| {
            let words: Vec<_> = run.split_whitespace().map(str::to_string).collect();
            let got = cargo_name_words(&words, cargo_at);
            (got != expected).then(|| format!("{run} gave {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
