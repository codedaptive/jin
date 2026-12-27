use crate::collected::Collected;
use crate::failed::Failed;
use crate::nodes::nodes;
use cjin_runner::Uncollected;
use std::collections::HashSet;

fn reports(output: &str) -> Result<Vec<Uncollected>, Failed> {
    let mut seen = HashSet::new();
    let mut reports = Vec::new();
    for data in output.lines().filter_map(|line| line.strip_prefix("CJIN_UNCOLLECTED ")) {
        let report: serde_json::Value = serde_json::from_str(data).map_err(|_| Failed::Incomplete)?;
        let path = report["path"].as_str().ok_or(Failed::Incomplete)?;
        let output = report["output"].as_str().ok_or(Failed::Incomplete)?;
        if seen.insert(path.to_owned()) {
            reports.push(Uncollected { path: path.into(), output: output.into(), unreadable: false });
        }
    }
    Ok(reports)
}

pub(crate) fn collection(output: &str, code: Option<i32>) -> Result<Collected, Failed> {
    let uncollected = reports(output)?;
    match code {
        Some(0 | 5) => {}
        Some(2) if !uncollected.is_empty() => {}
        _ => return Err(Failed::Exit),
    }
    let nodes = nodes(output);
    let count = output.lines().find_map(|line| line.strip_prefix("CJIN_COUNT "));
    if count.and_then(|n| n.parse::<usize>().ok()) != Some(nodes.len()) {
        return Err(Failed::Incomplete);
    }
    Ok(Collected { nodes, uncollected })
}
