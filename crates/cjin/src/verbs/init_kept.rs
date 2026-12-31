pub(crate) fn init_kept(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Vec<(String, Option<String>)> {
    let mut kept = Vec::new();
    for runner in runners {
        let init_builds_untraced_and_keeps_nothing = runner.kind == "cargo";
        if init_builds_untraced_and_keeps_nothing {
            continue;
        }
        for root in &runner.roots {
            let source = cjin_cases::source_key(&runner.name, &root.path);
            if refused.not_kept(&source, &runner.kind) {
                continue;
            }
            let why = refused.failed.contains(&source).then(|| refused.listing_why(&source));
            kept.push((source, why));
        }
    }
    kept
}
