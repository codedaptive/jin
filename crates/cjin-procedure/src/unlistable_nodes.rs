use cjin_cases::RunnerConfig;
use std::collections::BTreeMap;

pub(crate) fn unlistable_nodes(
    runners: &[RunnerConfig], nodes: &[(String, Vec<String>)],
    overlaps: &dyn Fn(&str, &str) -> bool, listing_failed: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<BTreeMap<String, (String, String)>, String> {
    let mut failed = BTreeMap::new();
    'node: for (id, _) in nodes {
        for runner in runners {
            for root in runner.roots.iter().filter(|root| overlaps(id, &root.path)) {
                let source = format!("{}:{}", runner.name, root.path);
                if let Some(why) = listing_failed(&source)? {
                    failed.insert(id.clone(), (source, why));
                    continue 'node;
                }
            }
        }
    }
    Ok(failed)
}
