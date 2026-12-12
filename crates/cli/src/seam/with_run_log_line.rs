const UNION: &str = "validation/jin/**/runs.log merge=union";
const RECEIPTS: &str = "validation/jin/** -diff merge=binary";

pub(crate) fn with_run_log_line(text: &str) -> Option<String> {
    let mut offset = 0;
    let mut after = None;
    for part in text.split_inclusive('\n') {
        offset += part.len();
        let line = part.strip_suffix('\n').unwrap_or(part);
        match line.strip_suffix('\r').unwrap_or(line) {
            UNION => return None,
            RECEIPTS if after.is_none() => after = Some(offset),
            _ => {}
        }
    }
    let (before, rest) = text.split_at(after.unwrap_or(text.len()));
    let gap = if before.is_empty() || before.ends_with('\n') { "" } else { "\n" };
    Some(format!("{before}{gap}{UNION}\n{rest}"))
}
