//! A `swift test` run read back: XCTest's console lines and Swift Testing's xUnit file.
use std::collections::BTreeMap;

/// Each test that ended, by the id `swift test list` gives it: its outcome (`pass`, `fail`, `skipped`) and seconds.
pub type Ended = BTreeMap<String, (String, f64)>;

/// The XCTest tests in `output`: `Test Case '-[Module.Class test]' passed (0.001 seconds).` (Darwin) or
/// `Test Case 'Class.test' ...` (Linux), each as `Module.Class/test`.
pub fn xctest(output: &str) -> Ended {
    let mut out = Ended::new();
    for line in output.lines() {
        let Some((test, rest)) = line.trim().strip_prefix("Test Case '").and_then(|r| r.split_once("' ")) else { continue };
        let mut words = rest.split_whitespace();
        let outcome = match words.next() {
            Some("passed") => "pass",
            Some("failed") => "fail",
            Some("skipped") => "skipped",
            _ => continue,
        };
        let seconds = words.next().and_then(|w| w.strip_prefix('(')).and_then(|w| w.parse().ok()).unwrap_or(0.0);
        let id = match test.strip_prefix("-[").and_then(|t| t.strip_suffix(']')).and_then(|t| t.split_once(' ')) {
            Some((class, method)) => format!("{class}/{method}"),
            None => test.rsplit_once('.').map_or(test.to_string(), |(class, method)| format!("{class}/{method}")),
        };
        out.insert(id, (outcome.to_string(), seconds));
    }
    out
}

/// The Swift Testing tests in `xml`, the xUnit file `swift test --xunit-output` writes for them: each
/// `<testcase classname="Module" name="function()">` as `Module.function()`, one whose class names a suite
/// (`Module.Suite`) as `Module.Suite/function()`; failed when it holds a `<failure`, skipped when it holds a `<skipped`.
pub fn testing(xml: &str) -> Ended {
    let mut out = Ended::new();
    let mut rest = xml;
    while let Some(at) = rest.find("<testcase ") {
        rest = &rest[at + "<testcase ".len()..];
        let head_end = rest.find('>').unwrap_or(rest.len());
        let head = &rest[..head_end];
        let body = if head.ends_with('/') { "" } else { &rest[head_end..rest.find("</testcase>").unwrap_or(head_end)] };
        let (Some(class), Some(name)) = (attribute(head, "classname"), attribute(head, "name")) else { continue };
        let seconds = attribute(head, "time").and_then(|t| t.parse().ok()).unwrap_or(0.0);
        let outcome = if body.contains("<failure") || body.contains("<error") {
            "fail"
        } else if body.contains("<skipped") {
            "skipped"
        } else {
            "pass"
        };
        let id = match class.split_once('.') {
            Some((module, suite)) => format!("{module}.{}/{name}", suite.replace('.', "/")),
            None => format!("{class}.{name}"),
        };
        out.insert(id, (outcome.to_string(), seconds));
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
