use crate::{holders, manifest_hash, package_root};
use cjin_cases::{JinConfig, TestCase, TestKind};
use std::path::Path;

pub(crate) fn stored_file(config: &JinConfig, top: &Path, state: &Path, case: &TestCase) -> Option<String> {
    let TestKind::Swift { .. } = &case.kind else { return None };
    let file = case.file();
    if !file.ends_with('/') {
        return Some(file);
    }
    let root = package_root(config.runner(&case.runner)?, &file)?;
    let saved = holders::load(state, &root, &manifest_hash(top, &root));
    let mut existing = saved.get(&case.id)?.iter().filter(|path| top.join(path).is_file());
    let one = existing.next()?;
    existing.next().is_none().then(|| one.clone())
}
