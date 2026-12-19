use super::cache_choice;

#[test]
fn cache_choice_selects_base_or_newest_ancestor() {
    let ancestors = [("old", "middle"), ("old", "base"), ("middle", "base"), ("other", "base")];
    let is_ancestor = |a: &str, b: &str| {
        if a == "fault" {
            return Err("4:x".to_owned());
        }
        Ok(ancestors.contains(&(a, b)))
    };
    for (cached, expected) in [
        (vec!["old", "base", "middle"], Ok(Some("base"))),
        (vec!["old", "middle"], Ok(Some("middle"))),
        (vec!["other", "middle"], Ok(Some("other"))),
        (vec!["middle", "other"], Ok(Some("middle"))),
        (vec!["unrelated"], Ok(None)),
        (vec![], Ok(None)),
        (vec!["middle", "fault"], Err("4:x")),
    ] {
        let cached: Vec<String> = cached.into_iter().map(str::to_owned).collect();
        let result = cache_choice("base", &cached, &is_ancestor);
        assert_eq!(result.as_ref().map(Option::as_deref).map_err(String::as_str), expected, "{cached:?}");
    }
}
