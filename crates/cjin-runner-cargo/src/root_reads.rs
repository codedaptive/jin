use cjin_rows::Row;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(super) struct RootReads<'a> {
    top: &'a Path,
    real_top: PathBuf,
    target: &'a Path,
    roots: &'a BTreeSet<PathBuf>,
    tracked: &'a BTreeSet<String>,
    resolve: &'a dyn Fn(&Path) -> Result<PathBuf, String>,
    seen: BTreeSet<PathBuf>,
    read: BTreeSet<PathBuf>,
}

impl<'a> RootReads<'a> {
    pub(super) fn new(
        top: &'a Path,
        real_top: PathBuf,
        target: &'a Path,
        roots: &'a BTreeSet<PathBuf>,
        tracked: &'a BTreeSet<String>,
        resolve: &'a dyn Fn(&Path) -> Result<PathBuf, String>,
    ) -> Self {
        Self { top, real_top, target, roots, tracked, resolve, seen: BTreeSet::new(), read: BTreeSet::new() }
    }

    pub(super) fn add(&mut self, rows: &[Row]) -> Result<(), String> {
        for row in rows {
            let path = self.top.join(&row.name);
            if !self.seen.insert(path.clone()) {
                continue;
            }
            if self.roots.contains(&path) {
                self.read.insert(path);
                continue;
            }
            let name = Path::new(&row.name);
            if name.is_relative() && self.real_top != self.top {
                let real = self.real_top.join(name);
                if self.roots.contains(&real) {
                    self.read.insert(real);
                    continue;
                }
            }
            if !super::build_output::build_output(&path, self.top, self.target, self.tracked) {
                self.read.insert((self.resolve)(&path)?);
            }
        }
        Ok(())
    }

    pub(super) fn contains(&self, path: &Path) -> bool {
        self.read.contains(path)
    }
}

#[cfg(test)]
#[path = "root_reads_tests.rs"]
mod tests;
