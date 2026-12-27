use super::Runners;

impl<'a> Runners<'a> {
    pub(crate) fn with_launch(self, launch: &'a (dyn Fn() + Sync)) -> Self {
        Self {
            cargo: self.cargo.with_launch(launch),
            python: self.python.with_launch(launch),
            swift: self.swift.with_launch(launch),
            ..self
        }
    }
}
