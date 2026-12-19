use crate::Swift;
use cjin_runner::{run_bounded, version_question};
use std::process::Command;

impl Swift<'_> {
    pub(super) fn build_version(&self, key: &(String, String), swift: &str, cwd: &std::path::Path) -> Result<String, String> {
        if let Some(answer) = self.versions.lock().unwrap_or_else(|e| e.into_inner()).get(key) {
            return answer.clone();
        }
        let answer = version_question(
            run_bounded(Command::new(swift).arg("--version").current_dir(cwd)),
            "swift", "swift --version", &key.1,
        );
        self.versions.lock().unwrap_or_else(|e| e.into_inner()).entry(key.clone()).or_insert(answer).clone()
    }
}
