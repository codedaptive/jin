use crate::quote_len::quote_len;

pub(crate) fn own_transcript(output: &str) -> String {
    let mut depth = 0;
    let mut own = String::with_capacity(output.len());
    let mut pending = None;
    let mut lines = output.lines();
    while let Some(raw) = lines.next() {
        for part in split_glued(raw) {
            let line = plain(part);
            if !keep(&line, &mut depth, &mut lines) {
                continue;
            }
            append(&mut own, &line, &mut pending);
            if header(&line) {
                let (end, unfinished) = quote_len(lines.clone().map(|line| {
                    (line, running(line), test_parts(line).map(|(name, _)| name))
                }));
                append_quote(&mut own, lines.by_ref().take(end), &unfinished);
            }
        }
    }
    own.pop();
    own
}

fn test_parts(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("test ")?;
    let (name, tail) = rest.split_at(rest.find(" ...")?);
    let name = name.strip_suffix(" - compile fail").or_else(|| name.strip_suffix(" - compile")).unwrap_or(name);
    let end = name.find(" - should panic").filter(|&i| i > 0).unwrap_or(name.len());
    Some((&name[..end], tail))
}

fn plain(line: &str) -> std::borrow::Cow<'_, str> {
    match test_parts(line) {
        Some((name, tail)) if "test ".len() + name.len() + tail.len() < line.len() => format!("test {name}{tail}").into(),
        _ => line.into(),
    }
}

fn status(text: &str) -> bool {
    matches!(text, "ok" | "FAILED" | "ignored")
        || text.strip_prefix("ignored, ").is_some_and(|reason| !reason.is_empty())
}

fn split_glued(line: &str) -> impl Iterator<Item = &str> {
    let mut next = Some(line);
    std::iter::from_fn(move || {
        let line = next.take()?;
        let Some((_, rest)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) else {
            return Some(line);
        };
        if status(rest.trim()) || !(running(rest) || rest.starts_with("test ") || header(rest)) {
            return Some(line);
        }
        next = Some(rest);
        Some(&line[..line.len() - rest.len()])
    })
}

fn append(own: &mut String, line: &str, pending: &mut Option<usize>) {
    if !line.is_empty() {
        if let Some(end) = pending.take().filter(|_| status(line)) {
            own.truncate(end);
        }
    }
    own.push_str(line);
    if line.starts_with("test ") && line.ends_with(" ... ") {
        *pending = Some(own.len());
    }
    own.push('\n');
}

fn header(line: &str) -> bool {
    line.starts_with("---- ") && line.ends_with(" stdout ----")
}

fn running(line: &str) -> bool {
    matches!(line.strip_prefix("running ").and_then(|s| s.split_once(' ')),
        Some((count, "test" | "tests")) if !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}

fn append_quote<'a>(own: &mut String, lines: impl Iterator<Item = &'a str>, unfinished: &[usize]) {
    let mut children = 0usize;
    let mut list = false;
    for (index, line) in lines.enumerate() {
        if line == "failures:" {
            list = true;
            continue;
        }
        if list && line.starts_with("    ") {
            continue;
        }
        list &= line.is_empty();
        if running(line) {
            children += usize::from(unfinished.binary_search(&index).is_err());
        } else if line.trim_start().starts_with("test result:") {
            children = children.saturating_sub(1);
        } else if !quoted_marker(line, children) {
            own.push_str(line);
            own.push('\n');
        }
    }
}

fn quoted_marker(line: &str, children: usize) -> bool {
    (children > 0 && header(line)) || (line.starts_with("test ") && line.contains(" ..."))
}

fn skip_cut_off_child(lines: &mut std::str::Lines<'_>, depth: usize) -> bool {
    let mut after = lines.clone();
    while after.clone().next().is_some_and(|line| {
        !status(line) && !line.starts_with("test result: ") && line != "failures:" && !header(line) && !running(line)
    }) {
        after.next();
    }
    if !after.clone().next().is_some_and(status) {
        return false;
    }
    let mut summaries = after.clone().take_while(|line| {
        let line = line.trim_start();
        !line.starts_with("Running ") && !line.starts_with("Doc-tests ")
    }).filter(|line| line.starts_with("test result: "));
    if summaries.nth(depth).is_some() {
        return false;
    }
    *lines = after;
    true
}

fn keep(line: &str, depth: &mut usize, lines: &mut std::str::Lines<'_>) -> bool {
    if running(line) {
        if *depth > 0 && skip_cut_off_child(lines, *depth) {
            return false;
        }
        *depth += 1;
    } else if line.starts_with("test result: ") && *depth > 0 {
        *depth -= 1;
        return *depth == 0;
    }
    *depth <= 1
}
