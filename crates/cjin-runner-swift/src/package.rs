//! A Swift package's targets, as `swift package describe --type json` describes them: SwiftPM's own answer for each
//! target's module and the files it is built from, never Jin's reading of `Package.swift`.
use cjin_cases::{path_join, path_within};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// One target of a package: its name; its module (SwiftPM's `c99name`), which test ids start with; whether it is a
/// test target; its folder; the targets of the same package it depends on, by name; the products of other packages it
/// depends on, by name; and the files it is built from, its sources as SwiftPM resolves them on disk (a new file
/// included) and its resources. Paths are relative to the repository, or absolute for a package outside it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Target {
    pub name: String,
    pub module: String,
    pub test: bool,
    pub folder: String,
    pub deps: Vec<String>,
    pub products: Vec<String>,
    pub files: Vec<String>,
}

impl Target {
    /// Whether the target is built from `file`: one of its sources, or inside one of its resources.
    pub fn holds(&self, file: &str) -> bool {
        self.files.iter().any(|f| path_within(f, file))
    }
}

/// A package: its folder (relative to the repository, or absolute outside it), its targets, its products (name and
/// targets), and the packages it depends on by a local path (identity and absolute path).
#[derive(Debug, Clone, Default)]
pub struct Package {
    pub root: String,
    pub targets: Vec<Target>,
    pub products: Vec<(String, Vec<String>)>,
    pub locals: Vec<(String, String)>,
}

impl Package {
    /// The package at `root` (relative to `top`, or absolute), described by `json` (what `swift package describe
    /// --type json` prints). Plugins, binary and system targets build no test and are left out.
    pub fn from_describe(top: &Path, root: &str, json: &str) -> Result<Package, String> {
        let value: Value = serde_json::from_str(json).map_err(|e| format!("{root}/Package.swift: cannot read its description: {e}"))?;
        let canonical = top.canonicalize().unwrap_or_else(|_| top.to_path_buf());
        let relative = |path: &str| -> String {
            let path = Path::new(path);
            path.strip_prefix(&canonical).or_else(|_| path.strip_prefix(top)).map_or_else(
                |_| path.to_string_lossy().into_owned(),
                |rest| rest.to_string_lossy().replace('\\', "/"),
            )
        };
        let mut targets = Vec::new();
        for target in value["targets"].as_array().into_iter().flatten() {
            let Some(name) = target["name"].as_str() else { continue };
            let kind = target["type"].as_str().unwrap_or("library");
            if !matches!(kind, "library" | "executable" | "test" | "macro") {
                continue;
            }
            let folder = path_join(root, &cjin_cases::normal_path(target["path"].as_str().unwrap_or_default()));
            let names = |key: &str| -> Vec<String> { target[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(String::from).collect() };
            let mut files: Vec<String> = names("sources").iter().map(|s| path_join(&folder, &cjin_cases::normal_path(s))).collect();
            files.extend(target["resources"].as_array().into_iter().flatten().filter_map(|r| r["path"].as_str()).map(relative));
            targets.push(Target {
                name: name.to_string(),
                module: target["c99name"].as_str().unwrap_or(name).to_string(),
                test: kind == "test",
                folder,
                deps: names("target_dependencies"),
                products: names("product_dependencies"),
                files,
            });
        }
        let products = value["products"].as_array().into_iter().flatten().filter_map(|p| {
            let targets = p["targets"].as_array()?.iter().filter_map(Value::as_str).map(String::from).collect();
            Some((p["name"].as_str()?.to_string(), targets))
        }).collect();
        let locals = value["dependencies"].as_array().into_iter().flatten().filter(|dep| dep["type"] == "fileSystem")
            .filter_map(|dep| Some((dep["identity"].as_str()?.to_string(), dep["path"].as_str()?.to_string()))).collect();
        Ok(Package { root: root.to_string(), targets, products, locals })
    }

    /// The target named `name`.
    pub fn target(&self, name: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.name == name)
    }

    /// The test target whose module is `module`.
    pub fn test_module(&self, module: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.test && t.module == module)
    }

    /// The test target whose folder holds `file`.
    pub fn test_target_of(&self, file: &str) -> Option<&Target> {
        self.targets.iter().filter(|t| t.test && path_within(&t.folder, file)).max_by_key(|t| t.folder.len())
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

    /// The files of this package `target` is built from: what each target of its closure is built from, as SwiftPM
    /// resolves it, and the package's `Package.swift`. A file inside the repository counts when git can see it
    /// (`visible`: tracked, or new and not ignored); a file of a package outside it always does. `Package.resolved`
    /// pins versions of packages from outside, which no file here holds: it is not among them.
    pub fn sources(&self, target: &str, visible: &BTreeSet<String>) -> Vec<String> {
        let mut files: BTreeSet<String> = self.closure(target).iter().flat_map(|t| t.files.iter().cloned()).collect();
        files.insert(path_join(&self.root, "Package.swift"));
        files.into_iter().filter(|f| Path::new(f).is_absolute() || visible.contains(f)).collect()
    }

    /// The products of other packages the closure of `target` depends on, by name.
    pub fn products_of(&self, target: &str) -> Vec<String> {
        let mut out: Vec<String> = self.closure(target).iter().flat_map(|t| t.products.iter().cloned()).collect();
        out.sort();
        out.dedup();
        out
    }

    /// The targets of the product `name` of this package.
    pub fn product(&self, name: &str) -> Option<&Vec<String>> {
        self.products.iter().find(|(product, _)| product == name).map(|(_, targets)| targets)
    }
}
