//! A Swift package's targets, as `swift package describe --type json` describes them: SwiftPM's own answer for each
//! target's module and the files it is built from, never Jin's reading of `Package.swift`.
use cjin_cases::{path_join, path_within};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// One target of a package: its name; its module (SwiftPM's `c99name`), which test ids start with; whether it is a
/// test target; its folder; the targets of the same package it depends on, by name; the products of other packages it
/// depends on, by name; the files it is built from, its sources as SwiftPM resolves them on disk (a new file
/// included) and its resources; which of them are its resources; the paths its manifest excludes; and, when its
/// manifest lists its sources, the only paths SwiftPM takes them from. Paths are relative to the repository, or
/// absolute for a package outside it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Target {
    pub name: String,
    pub module: String,
    pub test: bool,
    pub folder: String,
    pub deps: Vec<String>,
    pub products: Vec<String>,
    pub files: Vec<String>,
    pub resources: Vec<String>,
    pub exclude: Vec<String>,
    pub listed: Option<Vec<String>>,
}

impl Target {
    /// Whether the target is built from `file`: one of its sources, or inside one of its resources.
    pub fn holds(&self, file: &str) -> bool {
        self.files.iter().any(|f| path_within(f, file))
    }

    /// Whether `file` is one of the sources the target is compiled from: a test can be declared only there, never in
    /// one of its resources.
    pub fn declares(&self, file: &str) -> bool {
        self.holds(file) && !self.resources.iter().any(|r| path_within(r, file))
    }

    /// Whether `path` lies under one of the paths the target's manifest excludes: no source of it is there.
    pub fn excludes(&self, path: &str) -> bool {
        self.exclude.iter().any(|e| path_within(e, path))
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
    /// For each target, the products of other packages it depends on, each with the identity of the package its
    /// manifest names for it (`swift package dump-package`; none for a dependency by name alone).
    pub identities: Vec<(String, String, Option<String>)>,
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
            let resources: Vec<String> = target["resources"].as_array().into_iter().flatten().filter_map(|r| r["path"].as_str()).map(relative).collect();
            files.extend(resources.iter().cloned());
            targets.push(Target {
                name: name.to_string(),
                module: target["c99name"].as_str().unwrap_or(name).to_string(),
                test: kind == "test",
                folder,
                deps: names("target_dependencies"),
                products: names("product_dependencies"),
                files,
                resources,
                exclude: Vec::new(),
                listed: None,
            });
        }
        let products = value["products"].as_array().into_iter().flatten().filter_map(|p| {
            let targets = p["targets"].as_array()?.iter().filter_map(Value::as_str).map(String::from).collect();
            Some((p["name"].as_str()?.to_string(), targets))
        }).collect();
        let locals = value["dependencies"].as_array().into_iter().flatten().filter(|dep| dep["type"] == "fileSystem")
            .filter_map(|dep| Some((dep["identity"].as_str()?.to_string(), dep["path"].as_str()?.to_string()))).collect();
        Ok(Package { root: root.to_string(), targets, products, locals, identities: Vec::new() })
    }

    /// The target named `name`.
    pub fn target(&self, name: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.name == name)
    }

    /// The test target whose module is `module`.
    pub fn test_module(&self, module: &str) -> Option<&Target> {
        self.targets.iter().find(|t| t.test && t.module == module)
    }

    /// The test target built from `file`, as SwiftPM resolves its sources: never one whose folder merely holds it (an
    /// excluded file, or one outside the sources its manifest lists). A `file` ending in `/` is a test target's
    /// folder: the place of a test Ting cannot place, which belongs to that target as a whole (ruling 81).
    pub fn test_target_of(&self, file: &str) -> Option<&Target> {
        if let Some(folder) = file.strip_suffix('/') {
            return self.targets.iter().find(|t| t.test && t.folder == folder);
        }
        self.targets.iter().filter(|t| t.test && t.holds(file)).max_by_key(|t| t.folder.len())
    }

    /// Gives each target's product dependencies the identities of the packages `manifest` names for them, and each
    /// target the paths `manifest` excludes from it and the sources it lists.
    pub fn with_manifest(mut self, manifest: &crate::manifest::Manifest) -> Self {
        self.identities = manifest.places.iter()
            .flat_map(|place| place.products.iter().map(|(product, identity)| (place.name.clone(), product.clone(), identity.clone())))
            .collect();
        for target in &mut self.targets {
            if let Some(place) = manifest.places.iter().find(|p| p.name == target.name) {
                target.exclude = place.exclude.clone();
                target.listed = place.sources.clone();
            }
        }
        self
    }

    /// The products of other packages the closure of `target` depends on, each with the identity of the package named
    /// for it, when its manifest names one.
    pub fn product_deps(&self, target: &str) -> Vec<(String, Option<String>)> {
        let mut out: Vec<(String, Option<String>)> = self.closure(target).iter().flat_map(|t| t.products.iter().map(|product| {
            let identity = self.identities.iter().find(|(of, p, _)| of == &t.name && p == product).and_then(|(_, _, id)| id.clone());
            (product.clone(), identity)
        })).collect();
        out.sort();
        out.dedup();
        out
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

    /// The local packages (identity and absolute path) a dependency on `product` names (`manifest::locals_for`).
    pub fn locals_for(&self, product: &str, identity: Option<&str>) -> Vec<&(String, String)> {
        crate::manifest::locals_for(&self.locals, product, identity)
    }

    /// The files of this package `target` is built from: what each target of its closure is built from, as SwiftPM
    /// resolves it (a resource folder as every file in it), and the package's `Package.swift`. A file inside the
    /// repository counts when git can see it (`visible`: tracked, or new and not ignored); a file of a package outside
    /// it always does. `Package.resolved`
    /// pins versions of packages from outside, which no file here holds: it is not among them.
    pub fn sources(&self, target: &str, visible: &BTreeSet<String>) -> Vec<String> {
        let mut files: BTreeSet<String> = self.closure(target).iter().flat_map(|t| t.files.iter().cloned()).collect();
        files.insert(path_join(&self.root, "Package.swift"));
        let mut out = BTreeSet::new();
        for file in files {
            if Path::new(&file).is_absolute() {
                within_on_disk(Path::new(&file), &mut out);
            } else if visible.contains(&file) {
                out.insert(file);
            } else {
                out.extend(visible.iter().filter(|f| path_within(&file, f)).cloned());
            }
        }
        out.into_iter().collect()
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

/// `path` when it is a file, else every file below it, on disk (a package outside the repository, which git does not
/// list), into `out`.
fn within_on_disk(path: &Path, out: &mut BTreeSet<String>) {
    match std::fs::read_dir(path) {
        Ok(entries) => {
            for entry in entries.flatten() {
                within_on_disk(&entry.path(), out);
            }
        }
        Err(_) => {
            out.insert(path.to_string_lossy().into_owned());
        }
    }
}
