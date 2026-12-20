use crate::scope::Scope;

impl Scope {
    pub(crate) fn held_by(&mut self, holder: Option<String>) -> Option<String> {
        if let Some(file) = holder.as_ref().filter(|file| !self.declared.contains_key(*file)) {
            self.undeclared.insert(file.clone());
        }
        holder
    }
}
