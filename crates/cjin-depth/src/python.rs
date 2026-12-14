//! Measure each Python run separately and report the deepest run in each file.
use super::{glob, paths, Feedback, FeedbackConfig};
use std::collections::BTreeMap;

/// Each test supplies its id, source file and registered import edges from that run alone.
pub fn findings<'a>(
    tests: impl IntoIterator<Item = (&'a str, String, &'a [(String, String)])>,
    config: &FeedbackConfig,
) -> Vec<Feedback> {
    let mut files = BTreeMap::new();
    for (id, file, imports) in tests {
        files.entry(file).or_insert_with(Vec::new).push((id, imports));
    }
    let cap = config.max_depth.saturating_add(11);
    let mut found = Vec::new();
    for (file, runs) in files {
        if super::is_program(config, &file) {
            continue;
        }
        let mut tests = Vec::new();
        let mut best = paths::Path::default();
        let mut modules = 0;
        for (id, imports) in runs {
            let edges = imports.iter().map(|(a, b)| (a.as_str(), b.as_str()));
            let path = paths::longest(&file, edges, cap);
            if path.links.len() <= config.max_depth {
                continue;
            }
            tests.push(id.to_owned());
            modules = modules.max(path.reachable - 1);
            if path.links.len() > best.links.len() {
                best = path;
            }
        }
        if tests.is_empty() {
            continue;
        }
        tests.sort();
        let depth = best.links.len();
        let bound = if depth == cap { "at least " } else { "" };
        let verb = if tests.len() == 1 { "reaches" } else { "reach up to" };
        let nature = format!(
            "{} {verb} {modules} local modules. The longest path has {bound}{depth} links: {}.",
            tests.join(", "),
            describe(&file, &best)
        );
        let link = best.links.iter().find(|(_, to)| !config.interfaces.iter().any(|g| glob(g, to)));
        let recommendation = config.recommendations.then(|| match link {
            Some((from, to)) => {
                format!("give {from} an interface for {to} and test it with a stand-in that passes the interface contract.")
            }
            None => format!("test {file} with stand-ins that pass the interface contracts."),
        });
        found.push(Feedback { kind: "deep".into(), tests, nature, recommendation });
    }
    found
}

/// Name the members of each cycle and show which module made the outgoing import.
fn describe(file: &str, path: &paths::Path) -> String {
    let name = |entry: &str| match path.cycles.get(entry) {
        Some(members) => format!("{entry} (cycle: {})", members.join(", ")),
        None => entry.to_owned(),
    };
    let mut text = name(file);
    let mut entry = file;
    for &(from, to) in &path.links {
        if from != entry {
            text.push_str(&format!(" via {from}"));
        }
        text.push_str(" → ");
        text.push_str(&name(to));
        entry = to;
    }
    text
}
