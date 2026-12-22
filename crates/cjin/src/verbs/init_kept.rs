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
                || refused.tracer_faulted.contains(&source) || failed && runner.kind == "swift" {
                continue;
            }
            let why = failed.then(|| {
                refused.messages.iter().find(|m| m.starts_with(&format!("{source}:"))).cloned()
                    .unwrap_or_else(|| format!("{source}: its listing failed"))
            });
            kept.push((source, why));
        }
    }
    kept
}
