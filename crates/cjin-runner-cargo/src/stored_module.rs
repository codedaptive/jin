use super::Cargo;

impl Cargo<'_> {
    pub(super) fn stored_module(&self, file: &str) -> bool {
        for root in self.ctx.config.runners.iter().filter(|runner| runner.kind == "cargo")
            .flat_map(|runner| &runner.roots) {
            let _ = self.kept_place(&root.path, "");
        }
        let held = self.held_modules.lock().unwrap_or_else(|e| e.into_inner()).get(file).copied();
        if let Some(module) = held {
            if !self.placed.lock().unwrap_or_else(|e| e.into_inner()).values().any(|path| path == file) {
                return cjin_cases::is_test_module_file(file) || module;
            }
        }
        Cargo::is_test_module(self, file)
    }
}
