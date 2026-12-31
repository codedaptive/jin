use crate::collected::Collected;
use crate::failed::Failed;
use crate::nodes::nodes;
use cjin_runner::Uncollected;
use std::collections::HashSet;

fn reports(output: &str) -> Result<Vec<Uncollected>, Failed> {
    let mut seen = HashSet::new();
    let mut reports = Vec::new();
    for data in output.lines().filter_map(|line| line.strip_prefix("CJIN_UNCOLLECTED ")) {
        let unreadable = || Failed::Incomplete("the listing's CJIN_UNCOLLECTED line cannot be read".into());
        let report: serde_json::Value = serde_json::from_str(data).map_err(|_| unreadable())?;
        let path = report["path"].as_str().ok_or_else(unreadable)?;
        let output = report["output"].as_str().ok_or_else(unreadable)?;
        if seen.insert(path.to_owned()) {
            reports.push(Uncollected { path: path.into(), output: output.into(), unreadable: false });
        }
    }
    Ok(reports)
}

pub(crate) fn collection(output: &str, code: Option<i32>) -> Result<Collected, Failed> {
    if !matches!(code, Some(0 | 2 | 5)) {
        return Err(Failed::Exit);
    }
    let uncollected = reports(output).map_err(|failed| if code == Some(2) { Failed::Exit } else { failed })?;
    if code == Some(2) && uncollected.is_empty() {
        return Err(Failed::Exit);
    }
    let nodes = nodes(output);
    let text = output.lines().find_map(|line| line.strip_prefix("CJIN_COUNT "))
        .ok_or_else(|| Failed::Incomplete("the listing wrote no CJIN_COUNT line".into()))?;
    let counted = text.parse::<usize>()
        .map_err(|_| Failed::Incomplete(format!("the listing's CJIN_COUNT is no number: {text}")))?;
    let listed = nodes.len();
    if counted != listed {
        return Err(Failed::Incomplete(format!("the listing named {listed} tests, and pytest counted {counted}")));
    }
    Ok(Collected { nodes, uncollected })
}
