use std::path::Path;

#[cfg(test)]
#[path = "roots_tests.rs"]
mod tests;

pub fn package_roots(top: &Path, roots: &[String]) -> Result<Vec<String>, cjin_runner::RunFault> {
    let mut out = Vec::new();
    for root in roots {
        let manifest = top.join(root).join("Cargo.toml");
        if std::fs::read_to_string(&manifest).is_ok_and(|text| text.lines().any(|line| line.trim() == "[package]")) {
            out.push(root.clone());
            continue;
        }
        let packages = super::packages(top, std::slice::from_ref(root)).map_err(|error| match error {
            cjin_runner::RunFault::Failed(message) => cjin_runner::RunFault::Failed(cjin_runner::tool_fault(message)),
            stop => stop,
        })?;
        let inside: Vec<String> = packages.into_iter().map(|(_, folder, _)| folder)
            .filter(|folder| root.is_empty() || root == "." || cjin_cases::path_within(root, folder)).collect();
        if inside.is_empty() {
            let found = package_folders(top);
            let example = match found.as_slice() {
                [] => "no folder of this repository holds a Cargo.toml with a [package] table, so remove the cargo runner".to_string(),
                folders => format!("this repository's packages are in {}", folders.iter().map(|f| format!("{f:?}"))
                    .collect::<Vec<_>>().join(", ")),
            };
            return Err(cjin_runner::RunFault::Failed(cjin_cases::ToolFault::new(
                "no-package",
                "add the package's Cargo.toml at the root or remove the root from the runner's roots in jin.toml",
            ).error(&format!(
                "the cargo root {root:?} has no Cargo.toml with a [package] table at the root or in a listed workspace member below it; {example}."
            ))));
        }
        out.extend(inside);
    }
    out.sort();
    out.dedup();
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
