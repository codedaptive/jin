//! A Swift package's targets, as `swift package dump-package` describes them.
use cjin_cases::{path_join, path_within};
use serde_json::Value;
use std::path::Path;

/// One target of a package: its name, whether it is a test target, its folder relative to the repository, the
/// targets of the same package it depends on, by name; the products of other packages it depends on (product, and
/// the package when the manifest names it); and, relative to the repository, the paths its manifest excludes, the
/// sources it names (None: every file of its folder) and its resources.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Target {
    pub name: String,
    pub test: bool,
    pub folder: String,
    pub deps: Vec<String>,
    pub products: Vec<(String, Option<String>)>,
    pub exclude: Vec<String>,
    pub sources: Option<Vec<String>>,
    pub resources: Vec<String>,
}

impl Target {
    /// Whether the target is built from `file`: it lies in its folder, no excluded path holds it, and, when the
    /// manifest names the target's sources, one of them or one of its resources holds it.
    pub fn holds(&self, file: &str) -> bool {
        path_within(&self.folder, file) && !self.exclude.iter().any(|e| path_within(e, file))
            && self.sources.as_ref().is_none_or(|sources| sources.iter().chain(&self.resources).any(|s| path_within(s, file)))
    }
}

/// A package: its folder relative to the repository, its targets, its products (name and targets), and the
/// packages it depends on by a local path (identity and path, as the description gives it).
#[derive(Debug, Clone, Default)]
pub struct Package {
    pub root: String,
    pub targets: Vec<Target>,
    pub products: Vec<(String, Vec<String>)>,
    pub locals: Vec<(String, String)>,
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
            let inside = |path: &str| path_join(&folder, &cjin_cases::normal_path(path));
            let paths = |key: &str| -> Vec<String> { target[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(inside).collect() };
            let mut deps = Vec::new();
            let mut products = Vec::new();
            for dep in target["dependencies"].as_array().into_iter().flatten() {
                if let Some(name) = dep["byName"].get(0).or_else(|| dep["target"].get(0)).and_then(Value::as_str) {
                    deps.push(name.to_string());
                } else if let Some(product) = dep["product"].get(0).and_then(Value::as_str) {
                    products.push((product.to_string(), dep["product"].get(1).and_then(Value::as_str).map(String::from)));
                }
            }
            targets.push(Target {
                name: name.to_string(), test, deps, products, exclude: paths("exclude"),
                sources: target["sources"].as_array().map(|_| paths("sources")),
                resources: target["resources"].as_array().into_iter().flatten().filter_map(|r| r["path"].as_str()).map(inside).collect(),
                folder,
            });
        }
        let names: Vec<String> = targets.iter().map(|t| t.name.clone()).collect();
        for target in &mut targets {
            let (own, other): (Vec<String>, Vec<String>) = target.deps.drain(..).partition(|dep| names.contains(dep));
            target.deps = own;
            target.products.extend(other.into_iter().map(|product| (product, None)));
        }
        let products = value["products"].as_array().into_iter().flatten().filter_map(|p| {
            let targets = p["targets"].as_array()?.iter().filter_map(Value::as_str).map(String::from).collect();
            Some((p["name"].as_str()?.to_string(), targets))
        }).collect();
        let locals = value["dependencies"].as_array().into_iter().flatten().filter_map(|dep| {
            let local = dep["fileSystem"].get(0)?;
            Some((local["identity"].as_str()?.to_string(), local["path"].as_str()?.to_string()))
        }).collect();
        Ok(Package { root: root.to_string(), targets, products, locals })
    }

    /// The target named `name`.
    pub fn target(&self, name: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.name == name)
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

    /// The files of this package a test target is built from, of `files` (the repository's tracked files): what each
    /// target of its closure is built from (`Target::holds`) and the package's `Package.swift`. `Package.resolved`
    /// pins versions of packages from outside, which no file here holds: it is not among them.
    pub fn sources(&self, target: &str, files: &[String]) -> Vec<String> {
        let closure = self.closure(target);
        let manifest = path_join(&self.root, "Package.swift");
        files.iter().filter(|f| **f == manifest || closure.iter().any(|t| t.holds(f))).cloned().collect()
    }

    /// The products of other packages the closure of `target` depends on.
    pub fn products_of(&self, target: &str) -> Vec<(String, Option<String>)> {
        let mut out: Vec<(String, Option<String>)> = self.closure(target).iter().flat_map(|t| t.products.iter().cloned()).collect();
        out.sort();
        out.dedup();
        out
    }

    /// The path of the local package `package` (by the name the manifest gives it, or its identity), or, when
    /// none is named, of every local package.
    pub fn locals_named(&self, package: Option<&str>) -> Vec<&str> {
        self.locals.iter().filter(|(identity, path)| package.is_none_or(|name| {
            let last = path.rsplit('/').next().unwrap_or(path);
            identity.eq_ignore_ascii_case(name) || last.eq_ignore_ascii_case(name)
        })).map(|(_, path)| path.as_str()).collect()
    }

    /// The targets of the product `name` of this package.
    pub fn product(&self, name: &str) -> Option<&Vec<String>> {
        self.products.iter().find(|(product, _)| product == name).map(|(_, targets)| targets)
    }
}
