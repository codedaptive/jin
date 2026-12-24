pub trait BuildWrites {
    fn build_writes(&self, unit: &str) -> Result<Vec<String>, String>;
    fn save_build_writes(&self, unit: &str, files: &[String]) -> Result<(), String>;
}
