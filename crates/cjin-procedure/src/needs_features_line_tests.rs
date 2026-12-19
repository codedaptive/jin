// codechi:test zut
mod needs_features_line {
    use crate::needs_features_line::needs_features_line;

    #[test]
    fn needs_features_line_names_each_target_once_sorted() {
        let tail = "turn the feature on by default for Jin to prove them.";
        for (names, expected) in [
            (vec![], None),
            (
                vec!["web::api"],
                Some(format!("1 test target left out: they need features their package does not turn on by default: web::api; {tail}")),
            ),
            (
                vec!["web::api", "core::big", "web::api"],
                Some(format!(
                    "2 test targets left out: they need features their package does not turn on by default: core::big, web::api; {tail}"
                )),
            ),
        ] {
            let names: Vec<String> = names.into_iter().map(String::from).collect();
            assert_eq!(needs_features_line(&names), expected, "names {names:?}");
        }
    }
}
