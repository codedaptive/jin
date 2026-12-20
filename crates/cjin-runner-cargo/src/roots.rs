use std::path::Path;

#[cfg(test)]
#[path = "roots_tests.rs"]
mod tests;

pub fn package_roots(top: &Path, roots: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for root in roots {
        let manifest = std::fs::read_to_string(top.join(root).join("Cargo.toml")).unwrap_or_default();
        let has_package = manifest.lines().any(|line| line.trim() == "[package]");
        if has_package {
            out.push(root.clone());
            if !manifest.lines().any(|line| line.trim() == "[workspace]") {
                continue;
            }
        }
        let packages = super::packages(top, std::slice::from_ref(root)).map_err(|e| {
            if e.starts_with("4:") || cjin_runner::at_bound(&e) || cjin_runner::ended_by_stop(&e) {
                e
            } else {
                format!("4:{e}")
            }
        })?;
        let inside: Vec<String> = packages.into_iter().map(|(_, folder, _)| folder)
            .filter(|folder| root.is_empty() || root == "." || cjin_cases::path_within(root, folder)).collect();
        if !has_package && inside.is_empty() {
            let found = package_folders(top);
            let example = match found.as_slice() {
                [] => "no folder of this repository holds a Cargo.toml with a [package] table, so remove the cargo runner".to_string(),
                folders => format!("this repository's packages are in {}", folders.iter().map(|f| format!("{f:?}"))
                    .collect::<Vec<_>>().join(", ")),
            };
            return Err(format!(
                "4:the cargo root {root:?} holds no Cargo package: no Cargo.toml with a [package] table lies in it or in a folder \
                 below it that a workspace lists. Fix: in jin.toml, give the folder of a package (the folder holding its \
                 Cargo.toml) or a folder of packages; {example}."
            ));
        }
        out.extend(inside);
    }
    let mut seen = std::collections::HashSet::new();
    out.retain(|folder| seen.insert(cjin_cases::normal_path(folder)));
    out.sort();
    Ok(out)
}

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
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.')).map(|e| e.path())
            .filter(|path| !path.join("CACHEDIR.TAG").is_file()).collect();
        below.sort();
        pending.extend(below.into_iter().rev().map(|p| (p, depth + 1)));
    }
    found.sort();
    found.truncate(5);
    found
}
