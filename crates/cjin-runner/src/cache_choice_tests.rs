use super::cache_choice;

#[test]
fn cache_choice_selects_base_or_newest_ancestor() {
    let ancestors = [("old", "middle"), ("old", "base"), ("middle", "base"), ("other", "base")];
    for (case, cached, expected) in [
        ("base", vec!["old", "base", "middle"], Ok((Some("base"), vec![]))),
        ("newest", vec!["old", "middle"], Ok((Some("middle"), vec![]))),
        ("first_unrelated", vec!["other", "middle"], Ok((Some("other"), vec![]))),
        ("second_unrelated", vec!["middle", "other"], Ok((Some("middle"), vec![]))),
        ("unrelated", vec!["unrelated"], Ok((None, vec![]))),
        ("empty", vec![], Ok((None, vec![]))),
        ("ancestry_error", vec!["middle", "fault"], Err("4:x")),
        ("gone_with_ancestor", vec!["gone", "old"], Ok((Some("old"), vec!["gone"]))),
        ("gone_only", vec!["gone"], Ok((None, vec!["gone"]))),
        ("present", vec!["middle"], Ok((Some("middle"), vec![]))),
        ("exists_error", vec!["exists_fault"], Err("4:exists")),
    ] {
        let exists = |name: &str| {
            assert_ne!(case, "base", "base match must not call exists");
            match name {
                "gone" => Ok(false),
                "exists_fault" => Err("4:exists".to_owned()),
                _ => Ok(true),
            }
        };
        let is_ancestor = |a: &str, b: &str| {
            assert_ne!(case, "base", "base match must not call ancestry");
            assert!(a != "gone" && b != "gone", "gone commit reached ancestry");
            if a == "fault" { return Err("4:x".to_owned()); }
            Ok(ancestors.contains(&(a, b)))
        };
        let cached: Vec<String> = cached.into_iter().map(str::to_owned).collect();
        let result = cache_choice("base", &cached, &exists, &is_ancestor);
        let actual = result.as_ref().map(|(chosen, gone)| (chosen.as_deref(), gone.iter().map(String::as_str).collect::<Vec<_>>())).map_err(String::as_str);
        assert_eq!(actual, expected, "{case}");
    }
}
