use crate::shell_quote;

// (case, text, expected word)
type Row<'a> = (&'a str, &'a str, &'a str);

#[test]
fn shell_quote_writes_one_sh_word() {
    let rows: &[Row] = &[
        ("plain", "src/a.rs", "src/a.rs"),
        ("space", "a b", "'a b'"),
        ("quote", "it's", r"'it'\''s'"),
        ("dollar", "$HOME", "'$HOME'"),
        ("backtick", "a`b", "'a`b'"),
        ("allowed punctuation", "a_b-c.d/e+f,g:h@i%j=k", "a_b-c.d/e+f,g:h@i%j=k"),
        ("non-ascii", "café", "'café'"),
        ("newline", "a\nb", "'a\nb'"),
        ("tab", "a\tb", "'a\tb'"),
        ("bang", "!x", "'!x'"),
        ("star", "*", "'*'"),
        ("empty", "", "''"),
    ];
    let mut failures = Vec::new();
    for (name, text, expected) in rows {
        let got = shell_quote(text);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
