pub(super) fn init_remembered(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Result<Vec<(String, Option<String>)>, String> {
    if let Some(stop) = super::init_stop::init_stop(runners, refused) {
        return Err(stop);
    }
    let mut entries = Vec::new();
    for runner in runners {
        for root in &runner.roots {
            let source = format!("{}:{}", runner.name, root.path);
            if !refused.visited.contains(&source) || refused.faulted.iter().any(|(root, _)| root == &source) {
                continue;
            }
            let why = refused.failed.contains(&source).then(|| {
                let prefix = format!("{source}:");
                refused.messages.iter().find(|m| m.starts_with(&prefix)).cloned()
                    .unwrap_or_else(|| format!("{source}: its listing failed"))
            });
            entries.push((source, why));
        }
    }
    Ok(entries)
}
