//! A Swift package's targets, as `swift package dump-package` describes them.
use cjin_cases::path_join;
use serde_json::Value;
use std::path::Path;

/// One target of a package: its name, whether it is a test target, its folder relative to the repository, and the
/// targets of the same package it depends on, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub test: bool,
    pub folder: String,
    pub deps: Vec<String>,
}

/// A package: its folder relative to the repository and its targets.
#[derive(Debug, Clone, Default)]
pub struct Package {
    pub root: String,
    pub targets: Vec<Target>,
}

impl Package {
    /// The package at `root` (relative to `top`), described by `dump` (the JSON `swift package dump-package` prints). A
    /// target's folder is its `path` when the manifest gives one, else the first of SwiftPM's own places that exists
    /// (`Tests/<name>` for a test target; `Sources/<name>`, `Source/<name>`, `src/<name>` or `srcs/<name>` otherwise).
    /// Plugins, macros' host side and binary or system targets build no test and are left out.
    pub fn from_dump(top: &Path, root: &str, dump: &str) -> Result<Package, String> {
        let value: Value = serde_json::from_str(dump).map_err(|e| format!("{root}/Package.swift: cannot read its description: {e}"))?;
        let mut targets = Vec::new();
        for target in value["targets"].as_array().into_iter().flatten() {
            let Some(name) = target["name"].as_str() else { continue };
            let kind = target["type"].as_str().unwrap_or("regular");
            if !matches!(kind, "regular" | "test" | "executable" | "macro") {
                continue;
            }
            let test = kind == "test";
            let folder = match target["path"].as_str() {
                Some(path) => path_join(root, &cjin_cases::normal_path(path)),
                None => {
                    let places: &[&str] = if test { &["Tests"] } else { &["Sources", "Source", "src", "srcs"] };
                    let found = places.iter().map(|p| path_join(root, &format!("{p}/{name}"))).find(|f| top.join(f).is_dir());
                    found.unwrap_or_else(|| path_join(root, &format!("{}/{name}", places[0])))
                }
            };
            let deps = target["dependencies"].as_array().into_iter().flatten().filter_map(|dep| {
                dep["byName"].get(0).or_else(|| dep["target"].get(0)).and_then(Value::as_str).map(String::from)
            }).collect();
            targets.push(Target { name: name.to_string(), test, folder, deps });
        }
        let names: Vec<String> = targets.iter().map(|t| t.name.clone()).collect();
        for target in &mut targets {
            target.deps.retain(|dep| names.contains(dep));
        }
        Ok(Package { root: root.to_string(), targets })
    }

    /// The target named `name`.
    pub fn target(&self, name: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.name == name)
    }

    /// The test target whose folder holds `file`.
    pub fn test_target_of(&self, file: &str) -> Option<&Target> {
        self.targets.iter().filter(|t| t.test && cjin_cases::path_within(&t.folder, file)).max_by_key(|t| t.folder.len())
    }

    /// `target` and every target of the package it depends on, directly or not, by name.
    pub fn closure(&self, target: &str) -> Vec<&Target> {
        let mut out: Vec<&Target> = Vec::new();
        let mut todo = vec![target.to_string()];
        while let Some(name) = todo.pop() {
            let Some(found) = self.target(&name) else { continue };
            if out.iter().any(|t| t.name == found.name) {
                continue;
            }
            todo.extend(found.deps.iter().cloned());
            out.push(found);
        }
        out.sort_by(|a, b| a.folder.cmp(&b.folder));
        out
    }

    /// The files a test target is built from, of `files` (the repository's tracked files): every file in its folder
    /// and in the folders of the targets it depends on, and the package's `Package.swift` and `Package.resolved`.
    pub fn sources(&self, target: &str, files: &[String]) -> Vec<String> {
        let folders: Vec<String> = self.closure(target).iter().map(|t| t.folder.clone()).collect();
        let manifests = [path_join(&self.root, "Package.swift"), path_join(&self.root, "Package.resolved")];
        files.iter().filter(|f| folders.iter().any(|folder| cjin_cases::path_within(folder, f)) || manifests.contains(f)).cloned().collect()
    }
}
