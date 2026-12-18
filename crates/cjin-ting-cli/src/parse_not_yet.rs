use cjin_ting::NotYetWhy;

pub(crate) fn parse_not_yet(stdout: &str) -> Result<Option<NotYetWhy>, String> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(stdout) else { return Ok(None) };
    let Some(state) = answer.get("indexBuild") else { return Ok(None) };
    match (state.as_str(), answer.get("queuePlace").and_then(serde_json::Value::as_u64)) {
        (Some("building"), _) => Ok(Some(NotYetWhy::Building)),
        (Some("queued"), Some(place)) => Ok(Some(NotYetWhy::Queued(place))),
        _ => Err(format!("ccting answered an index build note Jin cannot read: {}", stdout.trim())),
    }
}
