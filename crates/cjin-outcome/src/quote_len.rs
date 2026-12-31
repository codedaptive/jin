use std::collections::BTreeSet;

pub(crate) fn quote_len<'a>(
    lines: impl Iterator<Item = (&'a str, bool, Option<&'a str>)>,
) -> (usize, Vec<usize>) {
    let mut open = Vec::new();
    let mut list = None;
    let mut fallback = None;
    let mut length = 0;
    for (index, (line, running, test)) in lines.enumerate() {
        length = index + 1;
        if running {
            if open.is_empty() && fallback.is_some_and(|(_, _, killed)| killed) {
                break;
            }
            open.push((index, BTreeSet::new()));
        } else if line.starts_with("test result: ") {
            let (end, killed) = list.take().unwrap_or((index, false));
            let Some((start, _)) = open.pop() else { return (end, Vec::new()) };
            fallback = Some((end, start, killed));
            continue;
        } else if let (Some((_, names)), Some(name)) = (open.last_mut(), test) {
            names.insert(name);
        }
        list = track_list(line, index, list, open.last().map(|(_, names)| names));
    }
    let mut unfinished: Vec<_> = open.into_iter().map(|(start, _)| start).collect();
    if let Some((end, start, _)) = fallback {
        unfinished.retain(|&index| index < start);
        unfinished.push(start);
        return (end, unfinished);
    }
    (length, unfinished)
}

fn track_list(
    line: &str,
    index: usize,
    list: Option<(usize, bool)>,
    printed: Option<&BTreeSet<&str>>,
) -> Option<(usize, bool)> {
    if line == "failures:" {
        return Some((index, true));
    }
    if line.is_empty() {
        return list;
    }
    let name = line.strip_prefix("    ")?;
    let (start, unmatched) = list?;
    Some((start, unmatched && !printed.is_some_and(|names| names.contains(name))))
}
