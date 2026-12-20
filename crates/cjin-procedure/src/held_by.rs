use crate::scope::Scope;
use crate::{undeclared_test_file, Known};
use std::collections::BTreeSet;

impl Scope {
    pub(crate) fn held_by(&self, holder: Option<String>, listed: impl Fn(&str) -> Known, held: &mut BTreeSet<String>) -> Option<String> {
        let holder = holder.filter(|file| self.declared.contains_key(file) || undeclared_test_file(file, &self.declared, listed(file)));
        held.extend(holder.iter().filter(|file| !self.declared.contains_key(*file)).cloned());
        holder
    }
}
