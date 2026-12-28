use super::{fault_key::fault_key, Cargo};

impl Cargo<'_> {
    pub(super) fn carry_meta_fault(&self, root: &str, owner: &str) {
        let passed = self.workspace_of(root).is_ok_and(|workspace| self.bound_faults.pass(&fault_key(&workspace), owner));
        if !passed && root != owner {
            self.bound_faults.move_to(root, &[root.to_owned(), owner.to_owned()]);
        }
    }
}

#[cfg(test)]
#[path = "carry_meta_fault_tests.rs"]
mod tests;
