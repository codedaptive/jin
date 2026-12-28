pub(crate) fn init_kept(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Vec<(String, Option<String>)> {
    let mut kept = Vec::new();
    for runner in runners {
        if runner.kind == "cargo" {
            continue;
        }
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            let failed = refused.failed.contains(&source);
            if !refused.visited.contains(&source) || refused.faulted.iter().any(|(root, _)| root == &source)
                || refused.stopped.as_ref().is_some_and(|(stopped, _, _)| stopped == &source)
                || refused.unkept.iter().any(|(unkept, _, _)| unkept == &source)
                || refused.tracer_faulted.contains(&source)
                || failed && (runner.kind == "swift" || !refused.seen.contains(&source)) {
                continue;
            }
            let why = failed.then(|| refused.listing_why(&source));
            kept.push((source, why));
        }
    }
    kept
}
