//! The targets a package's manifest declares, as `swift package dump-package` gives them: what `cjin init` and
//! `cjin new-test` need, which holds while a target's folder does not exist yet (a description would refuse it).
use cjin_cases::{path_join, path_within};
use serde_json::Value;
use std::path::Path;

/// One target as its manifest declares it: its name, its folder, whether it is a test target, the paths its manifest
/// excludes and, when the manifest lists them, the only paths its sources come from (relative to the repository);
/// the targets of its own package it depends on, by name; and the products of other packages it depends on, each with
/// the identity of the package named for it (none for a dependency by name alone).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Place {
    pub name: String,
    pub folder: String,
    pub test: bool,
    pub exclude: Vec<String>,
    pub sources: Option<Vec<String>>,
    pub deps: Vec<String>,
    pub products: Vec<(String, Option<String>)>,
}

impl Place {
    /// Whether SwiftPM would take `file` as one of this target's sources: inside its folder, under none of the paths
    /// it excludes, and, when its manifest lists its sources, under one of them.
    pub fn holds(&self, file: &str) -> bool {
        path_within(&self.folder, file) && !self.exclude.iter().any(|e| path_within(e, file))
            && self.sources.as_ref().is_none_or(|sources| sources.iter().any(|s| path_within(s, file)))
    }
}

/// A package's manifest: its targets, its products (name and targets), and the packages it depends on by a local path
/// (identity and absolute path).
#[derive(Debug, Clone, Default)]
pub struct Manifest {
    pub places: Vec<Place>,
    pub products: Vec<(String, Vec<String>)>,
    pub locals: Vec<(String, String)>,
}

/// The manifest of the package at `root` (relative to `top`) that `dump` gives. A target's folder is its `path` when
/// the manifest gives one, else the first of SwiftPM's own places that exists (`Tests/<name>` for a test target;
/// `Sources/<name>`, `Source/<name>`, `src/<name>` or `srcs/<name>` otherwise). Plugins, binary and system targets build
/// no test and are left out. A product dependency that names its package by the name the manifest gives that package
/// (`.package(name: "Fancy", path: ...)`) names it by its identity.
pub fn manifest(top: &Path, root: &str, dump: &str) -> Result<Manifest, String> {
    let value: Value = serde_json::from_str(dump).map_err(|e| format!("{root}/Package.swift: cannot read its manifest: {e}"))?;
    let aliases: Vec<(String, String)> = value["dependencies"].as_array().into_iter().flatten()
        .filter_map(|dep| dep.as_object()?.values().next()?.get(0))
        .filter_map(|dep| Some((dep["nameForTargetDependencyResolutionOnly"].as_str()?.to_string(), dep["identity"].as_str()?.to_string())))
        .collect();
    let identity = |package: &str| aliases.iter().find(|(name, _)| name.eq_ignore_ascii_case(package)).map_or(package, |(_, id)| id.as_str()).to_string();
    let mut places = Vec::new();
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
        let paths = |key: &str| -> Vec<String> {
            target[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(|p| path_join(&folder, &cjin_cases::normal_path(p))).collect()
        };
        let (exclude, sources) = (paths("exclude"), target["sources"].is_array().then(|| paths("sources")));
        let mut deps = Vec::new();
        let mut products = Vec::new();
        for dep in target["dependencies"].as_array().into_iter().flatten() {
            if let Some(name) = dep["byName"].get(0).or_else(|| dep["target"].get(0)).and_then(Value::as_str) {
                deps.push(name.to_string());
            } else if let Some(name) = dep["product"].get(0).and_then(Value::as_str) {
                products.push((name.to_string(), dep["product"].get(1).and_then(Value::as_str).map(identity)));
            }
        }
        places.push(Place { name: name.to_string(), folder, test, exclude, sources, deps, products });
    }
    let names: Vec<String> = places.iter().map(|p| p.name.clone()).collect();
    for place in &mut places {
        let (own, products): (Vec<String>, Vec<String>) = place.deps.drain(..).partition(|d| names.contains(d));
        place.deps = own;
        place.products.extend(products.into_iter().map(|name| (name, None)));
    }
    let products = value["products"].as_array().into_iter().flatten().filter_map(|p| {
        let targets = p["targets"].as_array()?.iter().filter_map(Value::as_str).map(String::from).collect();
        Some((p["name"].as_str()?.to_string(), targets))
    }).collect();
    let locals = value["dependencies"].as_array().into_iter().flatten().filter_map(|dep| dep["fileSystem"].get(0))
        .filter_map(|dep| Some((dep["identity"].as_str()?.to_string(), dep["path"].as_str()?.to_string()))).collect();
    Ok(Manifest { places, products, locals })
}

/// The local packages (identity and absolute path) of `locals` a dependency on `product` names: the one of `identity`,
/// identities compared as SwiftPM does, without case; for a dependency by name alone, the one named as the product
/// is, else every one.
pub fn locals_for<'a>(locals: &'a [(String, String)], product: &str, identity: Option<&str>) -> Vec<&'a (String, String)> {
    match identity {
        Some(identity) => locals.iter().filter(|(id, _)| id.eq_ignore_ascii_case(identity)).collect(),
        None => {
            let named: Vec<&(String, String)> = locals.iter().filter(|(id, _)| id.eq_ignore_ascii_case(product)).collect();
            if named.is_empty() { locals.iter().collect() } else { named }
        }
    }
}
