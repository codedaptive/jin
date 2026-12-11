use crate::run_step;

// (case, id, ad hoc words, options, expected step)
type Row<'a> = (&'a str, &'a str, &'a [&'a str], &'a [&'a str], &'a str);

#[test]
fn run_step_names_a_declared_id_or_the_ad_hoc_words() {
    let rows: &[Row] = &[
        ("declared plain", "unit", &[], &[], "ccjin run unit"),
        ("declared id with a space", "a b", &[], &[], "ccjin run 'a b'"),
        ("declared with --failed", "unit", &[], &["--failed"], "ccjin run unit --failed"),
        ("ad hoc", "cargo test", &["cargo", "test"], &[], "ccjin run -- cargo test"),
        ("ad hoc with --fresh", "cargo test", &["cargo", "test"], &["--fresh"], "ccjin run --fresh -- cargo test"),
        ("ad hoc word with a space", "sh -c echo hi", &["sh", "-c", "echo hi"], &[], "ccjin run -- sh -c 'echo hi'"),
        ("ad hoc word with a quote", "echo it's", &["echo", "it's"], &[], r"ccjin run -- echo 'it'\''s'"),
    ];
    let mut failures = Vec::new();
    for (name, id, adhoc, options, expected) in rows {
        let adhoc: Vec<String> = adhoc.iter().map(|word| word.to_string()).collect();
        let got = run_step(id, &adhoc, options);
        if got != *expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
        else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
