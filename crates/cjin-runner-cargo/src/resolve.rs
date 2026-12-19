use super::{Cargo, ask_ting::Paths, place_names::segment};
use cjin_cases::TestCase;
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn resolve(&self, case: &TestCase, strict: bool, found: &Paths, written: &Paths, raw: &Paths) -> Result<String, String> {
        let at = |paths: &Paths, depth| -> BTreeSet<String> {
            segment(case, depth).and_then(|name| paths.get(&name)).into_iter().flatten().cloned().collect()
        };
        for depth in [1, 2] {
            if let Some(file) = self.choose(case, &at(found, depth), strict)? { return Ok(file); }
        }
        let holder = at(written, 2);
        let guess = self.guess(case)?;
        if let Some(file) = guess.as_ref().filter(|g| holder.len() == 1 && holder.contains(*g)) {
            return Ok(file.clone());
        }
        let files = at(written, 1);
        if let Some(file) = self.choose(case, &files, strict)? { return Ok(file); }
        if let Some(file) = guess.filter(|g| files.len() > 1 && !files.contains(g)) {
            let named = segment(case, 1).and_then(|name| raw.get(&name));
            if named.is_some_and(|paths| paths.contains(&file)) { return Ok(file); }
        }
        self.target_folder(case)
    }
}
