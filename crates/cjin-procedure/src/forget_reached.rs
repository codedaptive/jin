use crate::prove::Run;
use crate::select::Selection;
use crate::write::owner_file;

impl Run<'_> {
    pub(crate) fn forget_reached(&self, picked: &Selection, id: &str, level: &str) -> Result<(), String> {
        let mut reached = picked.ignored.clone();
        if !picked.files.is_empty() {
            for test in &self.ignored {
                let Some(file) = owner_file(self.world, &self.scope, test)? else { continue };
                if picked.files.contains_key(&file) && (self.scope.owns(id, level, &file) || self.scope.owns_product(id, level, &file)) {
                    reached.insert(test.clone());
                }
            }
        }
        if reached.is_empty() {
            return Ok(());
        }
        let store = self.world.store;
        let tests: Vec<_> = reached.into_iter().collect();
        let registrations = store.registrations_of(&tests).map_err(|e| format!("4:{e}"))?;
        for (test, entries) in registrations.by_test {
            let keys: Vec<_> = entries.into_keys().collect();
            store.forget_test(&test, &keys).map_err(|e| format!("4:{e}"))?;
        }
        Ok(())
    }
}
