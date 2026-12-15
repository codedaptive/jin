//! Building the tree from the zones and the files.
use super::node::{Node, ROOT};
use super::tree::Tree;
use cjin_cases::ZoneConfig;
use std::collections::BTreeMap;

impl Tree {
    /// The tree of `files` (repository-relative, `/`-separated): the repository at the top, a node per zone holding
    /// the files under its paths, and a unit per file under its zone, or under the repository for a file no zone
    /// holds. `levels` are the level words, lowest first. Zones are taken as `jin.toml` declares them; no zone is
    /// guessed from folders.
    pub fn build(levels: &[String], zones: &[ZoneConfig], files: &[String]) -> Tree {
        let mut files: Vec<String> = files.to_vec();
        files.sort();
        files.dedup();
        let top = 2;
        let mut nodes = BTreeMap::new();
        let mut root = Node { id: ROOT.into(), tier: top, paths: Vec::new(), files: files.clone(), parent: None, children: Vec::new() };
        for zone in zones {
            let id = format!("zone:{}", zone.name);
            let paths: Vec<String> = zone.paths.iter().map(|p| p.trim_end_matches('/').to_string()).collect();
            let held: Vec<String> = files.iter().filter(|f| paths.iter().any(|p| inside(f, p))).cloned().collect();
            let mut node = Node { id: id.clone(), tier: 1, paths, files: held.clone(), parent: Some(ROOT.into()), children: Vec::new() };
            for file in held {
                node.children.push(unit(&mut nodes, &file, &id));
            }
            root.children.push(id.clone());
            nodes.insert(id, node);
        }
        for file in &files {
            if !nodes.contains_key(&format!("unit:{file}")) {
                root.children.push(unit(&mut nodes, file, ROOT));
            }
        }
        for node in nodes.values_mut() {
            node.children.sort();
        }
        root.children.sort();
        nodes.insert(ROOT.into(), root);
        Tree { nodes, levels: levels.to_vec() }
    }
}

fn unit(nodes: &mut BTreeMap<String, Node>, file: &str, parent: &str) -> String {
    let id = format!("unit:{file}");
    let node = Node { id: id.clone(), tier: 0, paths: vec![file.into()], files: vec![file.into()], parent: Some(parent.into()), children: Vec::new() };
    nodes.insert(id.clone(), node);
    id
}

/// Whether `file` is `path` or lies inside it, by whole path parts.
fn inside(file: &str, path: &str) -> bool {
    file == path || file.strip_prefix(path).is_some_and(|rest| rest.starts_with('/'))
}
