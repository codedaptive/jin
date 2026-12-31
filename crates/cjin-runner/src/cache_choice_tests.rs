use super::cache_choice;

#[test]
fn cache_choice_selects_base_or_newest_ancestor() {
    let ancestors = [("old", "middle"), ("old", "base"), ("middle", "base"), ("other", "base")];
    for (case, cached, expected) in [
        ("base", vec!["old", "base", "middle"], Ok(Some("base"))),
        ("newest", vec!["old", "middle"], Ok(Some("middle"))),
        ("first_unrelated", vec!["other", "middle"], Ok(Some("other"))),
        ("second_unrelated", vec!["middle", "other"], Ok(Some("middle"))),
        ("unrelated", vec!["unrelated"], Ok(None)),
        ("empty", vec![], Ok(None)),
        ("ancestry_error", vec!["middle", "fault"], Err(crate::StepFault::Run(crate::RunFault::Stopped(crate::StopKind::Ended, "x".into())))),
        ("gone_with_ancestor", vec!["gone", "old"], Ok(Some("old"))),
        ("gone_only", vec!["gone"], Ok(None)),
        ("present", vec!["middle"], Ok(Some("middle"))),
        ("exists_error", vec!["exists_fault"], Err(crate::StepFault::Run(crate::RunFault::Failed("4:exists".into())))),
    ] {
        let exists = |name: &str| {
            assert_ne!(case, "base", "base match must not call exists");
            match name {
                "gone" => Ok(false),
                "exists_fault" => Err(crate::StepFault::Run(crate::RunFault::Failed("4:exists".into()))),
                _ => Ok(true),
            }
        };
        let is_ancestor = |a: &str, b: &str| {
            assert_ne!(case, "base", "base match must not call ancestry");
            assert!(a != "gone" && b != "gone", "gone commit reached ancestry");
            if a == "fault" { return Err(crate::StepFault::Run(crate::RunFault::Stopped(crate::StopKind::Ended, "x".into()))); }
            Ok(ancestors.contains(&(a, b)))
        };
        let cached: Vec<String> = cached.into_iter().map(str::to_owned).collect();
        let result = cache_choice("base", &cached, &exists, &is_ancestor);
        let actual = result.as_ref().map(|chosen| chosen.as_deref());
        assert_eq!(actual, expected.as_ref().copied(), "{case}");
    }
}
