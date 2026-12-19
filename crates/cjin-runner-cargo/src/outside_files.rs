use cjin_rows::Row;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn outside_files(outside: &[Row], dir: &Path) -> Vec<Row> {
    let skipped = ["target", ".git", "tests", "benches", "examples"];
    let mut folders = BTreeSet::new();
    let mut files = Vec::new();
    for row in outside {
        let path = Path::new(&row.name);
        let Ok(relative) = path.strip_prefix(dir) else { continue };
        let Some(first) = relative.iter().next() else { continue };
        if skipped.iter().any(|name| first == *name) {
            continue;
        }
        folders.extend(path.ancestors().skip(1).take_while(|parent| *parent != dir));
        files.push(row);
    }
    files.retain(|row| !folders.contains(Path::new(&row.name)));
    files.sort_unstable();
    files.into_iter().cloned().collect()
}

#[cfg(test)]
#[path = "outside_files_tests.rs"]
mod tests;
