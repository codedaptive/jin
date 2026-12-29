use std::path::{Component, Path};

pub fn on_disk(top: &Path, file: &str) -> Result<Vec<String>, String> {
    if Path::new(file).components().any(|part| !matches!(part, Component::Normal(_))) {
        return Ok(Vec::new());
    }
    let root = top.join(file);
    let mut files = Vec::new();
    let mut todo = vec![root.clone()];
    while let Some(path) = todo.pop() {
        let link = path.is_symlink();
        if (path == root || link) && crate::inside_top(top, &path)?.is_none() {
            continue;
        }
        if path.is_file() {
            if let Ok(relative) = path.strip_prefix(top) {
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
            continue;
        }
        if path != root && link { continue; }
        if let Ok(entries) = std::fs::read_dir(path) {
            todo.extend(entries.flatten().map(|entry| entry.path()));
        }
    }
    Ok(files)
}
