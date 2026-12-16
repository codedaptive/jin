//! A cargo runner's roots as the packages they hold (ruling 67): one rule for `init` and `prove`.
use std::path::Path;

/// `roots` (relative to `top`) with each root that is no package's folder replaced by the folders of the packages of
/// its workspace that lie inside it, so a folder of packages (`crates`) is a root `init` and `prove` both accept. A
/// root holding a `Cargo.toml` with a `[package]` table is kept as it is, and nothing is asked of cargo for it. Err
/// `3:`, naming the fix, for a root that holds no package.
pub fn package_roots(top: &Path, roots: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for root in roots {
        let manifest = top.join(root).join("Cargo.toml");
        if std::fs::read_to_string(&manifest).is_ok_and(|text| text.lines().any(|line| line.trim() == "[package]")) {
            out.push(root.clone());
            continue;
        }
        let packages = super::packages(top, std::slice::from_ref(root)).map_err(|e| format!("4:{e}"))?;
        let inside: Vec<String> = packages.into_iter().map(|(_, folder, _)| folder)
            .filter(|folder| root.is_empty() || root == "." || cjin_cases::path_within(root, folder)).collect();
        if inside.is_empty() {
            let found = package_folders(top);
            let example = match found.as_slice() {
                [] => "no folder of this repository holds a Cargo.toml with a [package] table, so remove the cargo runner".to_string(),
                folders => format!("this repository's packages are in {}", folders.iter().map(|f| format!("{f:?}"))
                    .collect::<Vec<_>>().join(", ")),
            };
            return Err(format!(
                "3:the cargo root {root:?} holds no Cargo package: no Cargo.toml with a [package] table lies in it or in a folder \
                 below it that a workspace lists. Fix: in jin.toml, give the folder of a package (the folder holding its \
                 Cargo.toml) or a folder of packages; {example}."
            ));
        }
        out.extend(inside);
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// The folders below `top`, at most four deep and at most five of them, holding a `Cargo.toml` with a `[package]`
/// table; hidden folders and `target` are passed over.
fn package_folders(top: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![(top.to_path_buf(), 0)];
    while let Some((folder, depth)) = pending.pop() {
        let manifest = folder.join("Cargo.toml");
        if std::fs::read_to_string(&manifest).is_ok_and(|text| text.lines().any(|line| line.trim() == "[package]")) {
            let rel = folder.strip_prefix(top).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            found.push(if rel.is_empty() { ".".to_string() } else { rel });
        }
        if depth == 4 {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        let mut below: Vec<_> = entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.file_name() != "target").map(|e| e.path()).collect();
        below.sort();
        pending.extend(below.into_iter().rev().map(|p| (p, depth + 1)));
    }
    found.sort();
    found.truncate(5);
    found
}
