use super::Runners;

impl Runners<'_> {
    pub(crate) fn with_base(self, base: Option<String>) -> Self {
        Self {
            cargo: self.cargo.map(|cargo| cargo.with_base(base.clone())),
            swift: self.swift.with_base(base),
            ..self
        }
    }
}
