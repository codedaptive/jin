//! A `swift test` run read back: XCTest's console lines and Swift Testing's xUnit file.
use std::collections::BTreeMap;

/// How one test ended: `pass`, `fail` or `skipped`, its seconds, and its own diagnostics (no other test's).
#[derive(Debug, Clone, PartialEq)]
pub struct End {
    pub outcome: String,
    pub seconds: f64,
    pub output: String,
}

/// Each test that ended, by the id `swift test list` gives it.
pub type Ended = BTreeMap<String, End>;

/// The XCTest tests of test target `module` in `output`: `Test Case '-[Module.Class test]' passed (0.001 seconds).`
/// (Darwin) or `Test Case 'Class.test' ...` (Linux, which may leave the module out), each as `Module.Class/test`. A
/// test's output is the lines from its start to its end, so its failures are its own.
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
        out.insert(id, End { outcome: outcome.to_string(), seconds, output: lines.join("\n") });
    }
    out
}

/// `Module.Class/test` for XCTest's name of a test: `-[Module.Class test]`, `Module.Class.test` or `Class.test`.
fn xctest_id(test: &str, module: &str) -> String {
    if let Some((class, method)) = test.strip_prefix("-[").and_then(|t| t.strip_suffix(']')).and_then(|t| t.split_once(' ')) {
        return format!("{class}/{method}");
    }
    let (class, method) = test.rsplit_once('.').unwrap_or(("", test));
    let class = class.strip_prefix(&format!("{module}.")).unwrap_or(class);
    format!("{module}.{class}/{method}")
}

/// The Swift Testing tests in `xml`, the xUnit file `swift test --xunit-output` writes for them: each
/// `<testcase classname="Module" name="function()">` as `Module.function()`, one whose class names a suite
/// (`Module.Suite`) as `Module.Suite/function()`; failed when it holds a `<failure` or `<error`, skipped when it holds
/// a `<skipped`. A parameterised test may be written once per argument: its rows are one test, which fails when one
/// of them failed, and whose seconds are theirs together. A test's output is its failure messages. A `<testcase` the
/// file does not close (it was cut short) gives that test no end.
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
        let end = out.entry(id).or_insert_with(|| End { outcome: "pass".into(), seconds: 0.0, output: String::new() });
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

/// The Swift Testing tests that `output` (what `swift test` printed as it ran) says recorded an issue or failed, by
/// the name it prints for each (`bad()`, `up(by:)`), with those lines: what a run stopped before it wrote its xUnit
/// file still says for certain (ruling 73). A test printed by its display name (`"Nice name"`) cannot be told by its
/// id and is left out.
pub fn testing_failed(output: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for line in output.lines() {
        let Some((mark, rest)) = line.split_once("Test ") else { continue };
        if mark.chars().any(|c| c.is_ascii_alphanumeric() || c.is_ascii_punctuation()) || rest.starts_with('"') {
            continue;
        }
        let Some((name, _)) = rest.split_once(" recorded an issue").or_else(|| rest.split_once(" failed after ")) else { continue };
        let said = out.entry(name.to_string()).or_default();
        if !said.is_empty() {
            said.push('\n');
        }
        said.push_str(rest.trim_end());
    }
    out
}

fn attribute(head: &str, name: &str) -> Option<String> {
    let start = head.find(&format!(" {name}=\"")).map(|at| at + name.len() + 3)
        .or_else(|| head.starts_with(&format!("{name}=\"")).then(|| name.len() + 2))?;
    let end = head[start..].find('"')? + start;
    Some(head[start..end].replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
}

/// The `--filter` pattern that runs exactly the test `id`: its regular-expression characters escaped and anchored at
/// the start; at the end too for an XCTest id, while a Swift Testing id, which ends with its parameter list, takes no
/// `$` (Swift Testing does not match it).
pub fn filter(id: &str) -> String {
    let escaped: String = id.chars().flat_map(|c| {
        let special = "\\.+*?()[]{}|^$".contains(c);
        special.then_some('\\').into_iter().chain([c])
    }).collect();
    if id.ends_with(')') { format!("^{escaped}") } else { format!("^{escaped}$") }
}
