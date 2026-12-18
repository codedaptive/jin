use crate::cases::{FileKind, Listed};
use crate::prove::Run;
use crate::scope::{within, Changed};
use crate::select::Selection;
use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};

type Replacements = Vec<(TestCase, Vec<String>)>;

impl Run<'_> {
    pub(crate) fn dropped(&self, id: &str, level: &str, picked: &Selection, changed: &Changed, have: &BTreeSet<String>)
        -> Result<(Replacements, Vec<String>), String> {
        let mut cases = Vec::new();
        let mut lines = Vec::new();
        if picked.all.is_some() || picked.ids.is_empty() {
            return Ok((cases, lines));
        }
        let listed: BTreeSet<_> = self.listed.values().flatten().map(|l| &l.case.id).collect();
        let mut files = BTreeMap::new();
        for (test, why) in &picked.ids {
            if have.contains(test) || listed.contains(test) || why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
                continue;
            }
            let Some(file) = crate::write::file_of(self.world, test)? else { continue };
            if self.unchanged(&file, changed, picked) {
                files.entry(file).or_insert_with(Vec::new).push((test, why));
            }
        }
        let mut chosen = BTreeSet::new();
        for (file, missing) in files {
            let replacements = self.replacements(id, level, &file, have)?;
            let names = replacements.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
            let result = if names.is_empty() {
                "its file lists no test without a stored result, so nothing runs in its place".to_string()
            } else {
                format!("picked in its place: {names}")
            };
            if let Some(&(test, why)) = missing.first() {
                for case in replacements.values().filter(|case| chosen.insert(&case.id)) {
                    let mut reasons = vec![format!("in place of {test}, which no listing names now")];
                    reasons.extend(why.iter().cloned());
                    cases.push(((*case).clone(), reasons));
                }
            }
            for (test, why) in missing {
                lines.push(format!(
                    "{test} was picked ({}), but no listing names it now, though its file {file} is there and did not change: \
                     it is dropped from the picks; {result}.", why.join(", ")
                ));
            }
        }
        Ok((cases, lines))
    }

    fn unchanged(&self, file: &str, changed: &Changed, picked: &Selection) -> bool {
        if let Some(folder) = file.strip_suffix('/') {
            let folder = [folder.to_string()];
            let present = self.scope.states.0.iter().any(|(f, s)| s != cjin_rows::ABSENT && within(&folder, f));
            let moved = changed.files.iter().chain(picked.files.keys()).any(|f| within(&folder, f));
            return present && !moved;
        }
        self.scope.states.file(file) != cjin_rows::ABSENT && !changed.files.iter().any(|f| f == file) && !picked.files.contains_key(file)
    }

    fn replacements(&self, id: &str, level: &str, file: &str, have: &BTreeSet<String>) -> Result<BTreeMap<String, &TestCase>, String> {
        let mut candidates = BTreeMap::new();
        for listed in self.listed.values().flatten() {
            let same = listed.file == file || file.ends_with('/') && listed.file.starts_with(file);
            if same && !have.contains(&listed.case.id) && self.belongs(id, level, listed) {
                candidates.insert(listed.case.id.clone(), &listed.case);
            }
        }
        let ids: Vec<_> = candidates.keys().cloned().collect();
        let regs = self.world.store.registrations_of(&ids)?;
        let observations = self.world.store.observations_of(&ids)?;
        for ((test, key), seen) in observations {
            if !seen.is_empty() && regs.by_test.get(&test).is_some_and(|keys| keys.contains_key(&key)) {
                candidates.remove(&test);
            }
        }
        Ok(candidates)
    }

    fn belongs(&self, id: &str, level: &str, listed: &Listed) -> bool {
        match listed.kind {
            FileKind::Declared => self.scope.owns(id, level, &listed.file),
            FileKind::Product => self.scope.owns_product(id, level, &listed.file),
            FileKind::Target => self.scope.owns(id, level, listed.holder.as_deref().unwrap_or(&listed.file)),
            FileKind::Undeclared | FileKind::Untold => false,
        }
    }
}
