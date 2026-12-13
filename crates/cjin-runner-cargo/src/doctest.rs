//! Select one listed rustdoc example before launching it.

use super::{cargo, run_command::run_command, CargoBuild};
use std::path::Path;

impl CargoBuild {
    /// Uses the workspace listing when available, otherwise asks this package alone.
    pub(super) fn doc_names(&self, top: &Path, root: &str) -> Result<Vec<String>, String> {
        if let Some(names) = &self.doctests {
            return Ok(names.clone());
        }
        let manifest = top.join(root).join("Cargo.toml");
        let out = run_command(
            &cargo(),
            &["test", "--doc", "--manifest-path", &manifest.to_string_lossy(), "--", "--list", "--format", "terse"],
            top,
        )?;
        Ok(out.lines().filter_map(|l| l.strip_suffix(": test")).map(String::from).collect())
    }
}

/// Rustdoc splits test arguments at whitespace. Use one filter and exclude each other
/// match with a word absent from the requested name. The verdict still checks its full name.
pub(super) fn selector(names: &[String], name: &str) -> Result<Vec<String>, String> {
    if names.iter().filter(|s| *s == name).count() != 1 {
        return Err(format!("expected one doctest named {name}"));
    }
    if !name.contains(char::is_whitespace) {
        return Ok(vec!["--exact".into(), name.into()]);
    }
    let mut words: Vec<_> = name.split_whitespace().filter(|w| !w.starts_with('-')).collect();
    words.reverse();
    words.sort_by_key(|w| names.iter().filter(|n| n.contains(*w)).count());
    'filter: for word in words {
        let mut args = vec![word.to_owned()];
        for other in names.iter().filter(|n| n.as_str() != name && n.contains(word)) {
            let Some(skip) = other.split_whitespace().find(|w| !name.contains(*w)) else { continue 'filter };
            args.push(format!("--skip={skip}"));
        }
        return Ok(args);
    }
    Err(format!("rustdoc cannot select {name} alone"))
}
