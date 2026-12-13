//! The code slop warning: tests too deep (spec section 11, kind deep).

use cjin_cases::FeedbackConfig;
use cjin_report::Feedback;
mod packages;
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
        let Some(tested) = package_id(&meta, &manifest) else { continue };
        let Some(package) = packages.get(&tested) else { continue };
        if !package.has_lib || config.programs.iter().any(|p| glob(p, &package.name)) {
            continue;
        }
        let mut memo = HashMap::new();
        let mut best: Vec<String> = Vec::new();
        for first in package.normal.iter().chain(&package.dev) {
            let path = longest(first, &packages, &mut memo, &mut Vec::new());
            if path.len() > best.len() {
                best = path;
            }
        }
        let depth = best.len();
        if depth <= config.max_depth {
            continue;
        }
        let compiled = reach(package, &packages);
        let names: Vec<&str> = std::iter::once(package.name.as_str())
            .chain(best.iter().filter_map(|id| packages.get(id).map(|p| p.name.as_str())))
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

/// The longest path of normal local library dependencies starting at `id`, `id` included. Cargo forbids cycles of
/// normal dependencies; `on_path` guards against one anyway.
fn longest(
    id: &str,
    packages: &HashMap<String, Package>,
    memo: &mut HashMap<String, Vec<String>>,
    on_path: &mut Vec<String>,
) -> Vec<String> {
    if let Some(found) = memo.get(id) {
        return found.clone();
    }
    if on_path.iter().any(|p| p == id) {
        return Vec::new();
    }
    on_path.push(id.to_string());
    let mut best = Vec::new();
    for dep in packages.get(id).map(|p| p.normal.as_slice()).unwrap_or(&[]) {
        let path = longest(dep, packages, memo, on_path);
        if path.len() > best.len() {
            best = path;
        }
    }
    on_path.pop();
    let mut path = vec![id.to_string()];
    path.extend(best);
    memo.insert(id.to_string(), path.clone());
    path
}

/// How many local crates a test of `package` compiles: everything its normal and dev dependencies reach.
fn reach(package: &Package, packages: &HashMap<String, Package>) -> usize {
    let mut seen = std::collections::HashSet::new();
    let mut stack: Vec<&String> = package.normal.iter().chain(&package.dev).collect();
    while let Some(id) = stack.pop() {
        if seen.insert(id.clone()) {
            stack.extend(packages.get(id).map(|p| p.normal.iter().collect::<Vec<_>>()).unwrap_or_default());
        }
    }
    seen.len() + 1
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
