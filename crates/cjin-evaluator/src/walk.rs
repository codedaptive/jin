use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(super) fn walk<I>(dir: &Path, read: impl Fn(&Path) -> io::Result<I>) -> io::Result<Vec<PathBuf>>
where
    I: IntoIterator<Item = io::Result<(PathBuf, bool)>>,
{
    let mut leaves = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let entries = match read(&folder) {
            Ok(entries) => entries,
            Err(e) if folder == dir => return Err(e),
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(_) => {
                leaves.push(folder);
                continue;
            }
        };
        let children = entries.into_iter()
            .filter(|item| !matches!(item, Err(e) if e.kind() == ErrorKind::NotFound))
            .collect::<io::Result<Vec<_>>>();
        let Ok(children) = children else {
            leaves.push(folder);
            continue;
        };
        for (path, is_dir) in children {
            if is_dir { pending.push(path); } else { leaves.push(path); }
        }
    }
    Ok(leaves)
}
