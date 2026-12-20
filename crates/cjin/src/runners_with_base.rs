use super::Runners;

impl Runners<'_> {
    pub(crate) fn with_base(self, base: Option<String>) -> Self {
        Self {
            cargo: self.cargo.with_base(base.clone()),
            python: self.python,
            swift: self.swift.with_base(base),
        }
    }
}
