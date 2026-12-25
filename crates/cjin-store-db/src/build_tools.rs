use crate::Database;

impl Database {
    pub(crate) fn build_tools(&self, runner: &str, tools: &[(String, String)]) -> Vec<(String, String)> {
        if !runner.is_empty() || !tools.is_empty() {
            return tools.to_vec();
        }
        self.7.iter().map(|build| ("cjin".to_string(), build.clone())).collect()
    }
}
