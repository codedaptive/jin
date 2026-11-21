use super::run_pattern::run_pattern;

#[test]
fn run_pattern_selects_exactly_the_named_tests_or_gives_none() {
    let rows: [(&[&str], Option<&str>); 8] = [
        (&["TestA", "TestB"], Some("^(TestA|TestB)$")),
        (&["TestTable", "TestTable/case_2"], Some("^(TestTable)$/^(case_2)$")),
        (&["TestT/a", "TestT/b"], Some("^(TestT)$/^(a|b)$")),
        (&["TestT/x.y(z)"], Some(r"^(TestT)$/^(x\.y\(z\))$")),
        (&["TestA", "TestT/a"], None),
        (&["TestA/x", "TestB/y"], None),
        (&["TestA/x", "TestA/y", "TestB/x", "TestB/y"], Some("^(TestA|TestB)$/^(x|y)$")),
        (&[], None),
    ];
    for (names, expected) in rows {
        let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
        assert_eq!(run_pattern(&names).as_deref(), expected, "{names:?}");
    }
}
