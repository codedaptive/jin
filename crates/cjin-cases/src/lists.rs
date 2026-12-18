use crate::{path_within, RunnerConfig, TestCase};

impl RunnerConfig {
    pub fn lists(&self, test: &str) -> bool {
        let case = TestCase::parse(test, self).map(|case| case.file());
        let file = match case.as_deref() {
            Some(file) => file,
            None => {
                let extension = match self.kind.as_str() {
                    "pytest" => "py",
                    "swift" => "swift",
                    _ => "rs",
                };
                if std::path::Path::new(test).extension() != Some(extension.as_ref()) {
                    return false;
                }
                test
            }
        };
        self.roots.iter().any(|root| path_within(&root.path, file))
    }
}
