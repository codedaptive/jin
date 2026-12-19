use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct End {
    pub reported: bool,
    pub outcome: String,
    pub seconds: f64,
    pub output: String,
    pub why: String,
}

pub type Ended = BTreeMap<String, End>;

pub fn xctest(output: &str, module: &str) -> Ended {
    let mut out = Ended::new();
    let mut open: Option<(String, Vec<&str>)> = None;
    for line in output.lines() {
        let Some((test, rest)) = line.trim().strip_prefix("Test Case '").and_then(|r| r.split_once("' ")) else {
            if let Some((_, lines)) = open.as_mut() {
                lines.push(line);
            }
            continue;
        };
        let id = xctest_id(test, module);
        let mut words = rest.split_whitespace();
        let outcome = match words.next() {
            Some(word) if word.starts_with("started") => {
                open = Some((id, vec![line]));
                continue;
            }
            Some("passed") => "pass",
            Some("failed") => "fail",
            Some("skipped") => "skipped",
            _ => continue,
        };
        let seconds = words.next().and_then(|w| w.strip_prefix('(')).and_then(|w| w.parse().ok()).unwrap_or(0.0);
        let mut lines = match open.take() {
            Some((started, lines)) if started == id => lines,
            _ => Vec::new(),
        };
        lines.push(line);
        out.insert(id, End { reported: true, outcome: outcome.to_string(), seconds, output: lines.join("\n"), why: String::new() });
    }
    out
}

fn xctest_id(test: &str, module: &str) -> String {
    if let Some((class, method)) = test.strip_prefix("-[").and_then(|t| t.strip_suffix(']')).and_then(|t| t.split_once(' ')) {
        return format!("{class}/{method}");
    }
    let (class, method) = test.rsplit_once('.').unwrap_or(("", test));
    let class = class.strip_prefix(&format!("{module}.")).unwrap_or(class);
    format!("{module}.{class}/{method}")
}

pub fn testing(xml: &str) -> Ended {
    let mut out = Ended::new();
    let mut rest = xml;
    while let Some(at) = rest.find("<testcase ") {
        rest = &rest[at + "<testcase ".len()..];
        let Some(head_end) = rest.find('>') else { break };
        let head = &rest[..head_end];
        let next = rest.find("<testcase ").unwrap_or(rest.len());
        let body = match rest.find("</testcase>") {
            _ if head.ends_with('/') => "",
            Some(end) if end < next => &rest[head_end..end],
            _ => continue,
        };
        let (Some(class), Some(name)) = (attribute(head, "classname"), attribute(head, "name")) else { continue };
        let seconds: f64 = attribute(head, "time").and_then(|t| t.parse().ok()).unwrap_or(0.0);
        let outcome = if body.contains("<failure") || body.contains("<error") {
            "fail"
        } else if body.contains("<skipped") {
            "skipped"
        } else {
            "pass"
        };
        let messages: Vec<String> = body.split('<').skip(1).filter(|tag| tag.starts_with("failure") || tag.starts_with("error"))
            .filter_map(|tag| attribute(&format!(" {tag}"), "message")).collect();
        let id = match class.split_once('.') {
            Some((module, suite)) => format!("{module}.{}/{name}", suite.replace('.', "/")),
            None => format!("{class}.{name}"),
        };
        let end = out.entry(id).or_insert_with(|| End { reported: true, outcome: "pass".into(), ..End::default() });
        end.seconds += seconds;
        let rank = |o: &str| ["pass", "skipped", "fail"].iter().position(|r| *r == o).unwrap_or(0);
        if rank(outcome) > rank(&end.outcome) {
            end.outcome = outcome.to_string();
        }
        for message in messages {
            if !end.output.is_empty() {
                end.output.push('\n');
            }
            end.output.push_str(&message);
        }
    }
    out
}

fn attribute(head: &str, name: &str) -> Option<String> {
    let start = head.find(&format!(" {name}=\"")).map(|at| at + name.len() + 3)
        .or_else(|| head.starts_with(&format!("{name}=\"")).then(|| name.len() + 2))?;
    let end = head[start..].find('"')? + start;
    Some(head[start..end].replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
}

pub fn filter(id: &str) -> String {
    let escaped: String = id.chars().flat_map(|c| {
        let special = "\\.+*?()[]{}|^$".contains(c);
        special.then_some('\\').into_iter().chain([c])
    }).collect();
    if id.ends_with(')') { format!("^{escaped}") } else { format!("^{escaped}$") }
}
