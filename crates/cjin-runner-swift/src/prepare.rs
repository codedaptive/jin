use crate::{package_error::package_error, Swift};
use cjin_cases::TestCase;
use cjin_runner::RunError;
use std::collections::BTreeMap;

impl Swift<'_> {
    pub fn prepare(&self, cases: &[(TestCase, Vec<String>)]) -> Result<(), RunError> {
        let mut wanted = BTreeMap::new();
        for (case, _) in cases {
            let Some(runner) = self.ctx.config.runner(&case.runner).filter(|r| r.kind == "swift") else { continue };
            let key = self.package_key(runner, &case.file())?;
            let package = self.package_at(&self.swift(Some(runner)), &key, &key)
                .map_err(package_error(&self.bound_faults, &key))
                .map_err(cjin_runner::before_start)?;
            wanted.insert(key, (runner, package));
        }
        for (key, (runner, package)) in wanted {
            self.build(runner, &package, "build-timeout")
                .map_err(package_error(&self.bound_faults, &key))
                .map_err(cjin_runner::before_start)?;
        }
        Ok(())
    }
}
