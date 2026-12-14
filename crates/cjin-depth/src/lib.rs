//! The code slop warning: tests too deep (spec section 11, kind deep).

use cjin_cases::FeedbackConfig;
use cjin_report::Feedback;
mod packages;
mod paths;
pub mod python;
use packages::{local_packages, package_id};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// One local package of a workspace: its name, whether it has a library, and its local library dependencies by
/// kind (normal and dev; build scripts' dependencies and procedural macros are not counted).
struct Package {
    name: String,
    has_lib: bool,
    normal: Vec<String>,
    dev: Vec<String>,
}

/// The deep findings for `tests` (test id and its package root): per tested package whose depth is over
/// `max_depth`, one finding naming its tests, its depth, its longest path and how many local crates it compiles.
pub fn deep_feedback(
    top: &std::path::Path,
    metadata: &BTreeMap<String, std::sync::Arc<Value>>,
    tests: &[(&str, &str)],
    config: &FeedbackConfig,
) -> Vec<Feedback> {
    let mut by_root: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (id, root) in tests {
        by_root.entry(root).or_default().push(id.to_string());
    }
    let mut out = Vec::new();
    for (root, ids) in by_root {
        let Some(meta) = metadata.get(root) else { continue };
        let packages = local_packages(&meta);
        let manifest = top.join(root).join("Cargo.toml");
        let Some(tested) = package_id(&meta, &manifest) else {
            continue;
        };
        let Some(package) = packages.get(&tested) else { continue };
        if !package.has_lib || is_program(config, &package.name) {
            continue;
        }
        // Only the test target takes dev edges. Its package can also occur as a normal dependency.
        let direct = package.normal.iter().chain(&package.dev).map(|id| ("", id.as_str()));
        let normal = packages.iter().flat_map(|(id, p)| p.normal.iter().map(move |child| (id.as_str(), child.as_str())));
        let best = paths::longest("", direct.chain(normal), usize::MAX);
        let compiled = best.reachable;
        let depth = best.links.len();
        if depth <= config.max_depth {
            continue;
        }
        let names: Vec<&str> = std::iter::once(package.name.as_str())
            .chain(best.links.iter().filter_map(|(_, id)| packages.get(*id).map(|p| p.name.as_str())))
            .collect();
        let nature = format!(
            "{} tests of {} compile {compiled} local crates; the longest path has {depth} links: {}.",
            ids.len(),
            package.name,
            names.join(" → ")
        );
        let link = names.windows(2).find(|pair| !config.interfaces.iter().any(|g| glob(g, pair[1])));
        let recommendation = match (config.recommendations, link) {
            (false, _) => None,
            (true, Some(pair)) => Some(format!("make {} depend on an interface of {} (a trait crate), not on {} itself; test {} with a stand-in that passes that interface's contract tests.", pair[0], pair[1], pair[1], pair[0])),
            (true, None) => Some(format!("test {} through the interfaces it depends on, with stand-ins that pass their contract tests.", package.name)),
        };
        out.push(Feedback { kind: "deep".into(), tests: ids, nature, recommendation });
    }
    out
}

/// Program tests are exempt from depth feedback.
pub fn is_program(config: &FeedbackConfig, name: &str) -> bool {
    config.programs.iter().any(|pattern| glob(pattern, name))
}

/// Whether `name` matches `pattern`, where `*` matches any run of characters.
fn glob(pattern: &str, name: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return pattern == name;
    }
    let mut rest = name;
    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            let Some(r) = rest.strip_prefix(part) else { return false };
            rest = r;
        } else if i == parts.len() - 1 {
            return rest.ends_with(part);
        } else {
            let Some(at) = rest.find(part) else { return false };
            rest = &rest[at + part.len()..];
        }
    }
    true
}
