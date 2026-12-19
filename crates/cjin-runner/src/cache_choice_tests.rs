use super::cache_choice;

#[test]
fn cache_choice_selects_base_or_newest_ancestor() {
    let ancestors = [("old", "middle"), ("old", "base"), ("middle", "base"), ("other", "base")];
    let is_ancestor = |a: &str, b: &str| ancestors.contains(&(a, b));
    for (cached, expected) in [
        (vec!["old", "base", "middle"], Some("base")),
        (vec!["old", "middle"], Some("middle")),
        (vec!["other", "middle"], Some("other")),
        (vec!["middle", "other"], Some("middle")),
        (vec!["unrelated"], None),
        (vec![], None),
    ] {
        let cached: Vec<String> = cached.into_iter().map(str::to_owned).collect();
        assert_eq!(cache_choice("base", &cached, &is_ancestor).as_deref(), expected, "{cached:?}");
    }
}
