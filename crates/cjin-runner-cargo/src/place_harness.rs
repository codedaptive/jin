use super::{Cargo, Paths};
use crate::place_names::{segment, shared_names};
use cjin_cases::TestCase;
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn place_harness(
        &self, cases: &[&TestCase], compiled: &BTreeSet<String>, local: &BTreeSet<String>, answer: Option<&(Paths, Paths)>,
    ) -> Result<(), String> {
        let Some((declared, raw)) = answer else {
            for case in cases {
                self.put(case, self.target_folder(case)?);
            }
            return Ok(());
        };
        let ours = |paths: &Paths| -> Paths {
            local.iter().filter_map(|name| {
                let files = paths.get(name)?.iter().filter(|p| p.ends_with(".rs") && compiled.contains(*p));
                Some((name.clone(), files.cloned().collect()))
            }).collect()
        };
        let found = ours(declared);
        let shared = shared_names(cases, &found);
        let written = ours(raw);
        for case in cases {
            let strict = segment(case, 1).is_some_and(|name| shared.contains(&name));
            self.put(case, self.resolve(case, strict, &found, &written, raw)?);
        }
        Ok(())
    }
}
