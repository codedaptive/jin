use std::path::Path;

pub(crate) type ReachCommand =
    fn(run: &[String], files: &[String], folder: &Path, at_top: bool) -> Result<Vec<String>, String>;
