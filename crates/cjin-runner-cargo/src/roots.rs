use std::path::Path;

pub fn package_roots(top: &Path, roots: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for root in roots {
        let folder = top.join(root);
        if !folder.is_dir() || std::fs::read_to_string(folder.join("Cargo.toml"))
            .is_ok_and(|text| text.lines().any(|line| line.trim() == "[package]")) {
            out.push(root.clone());
            continue;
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
        if inside.is_empty() {
            out.push(root.clone());
        }
        out.extend(inside);
    }
    out.sort();
    out.dedup();
    Ok(out)
}
