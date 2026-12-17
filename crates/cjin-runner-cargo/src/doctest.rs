//! Select one listed rustdoc example before launching it.

use super::{cargo, run_command::run_command_in, CargoBuild};
use std::path::Path;

impl CargoBuild {
    /// Uses the workspace listing when available, otherwise asks this package alone.
    pub(super) fn doc_names(&self, top: &Path, root: &str) -> Result<Vec<String>, String> {
        if let Some(names) = &self.doctests {
            return Ok(names.clone());
        }
        let manifest = top.join(root).join("Cargo.toml");
        let out = run_command_in(
            &cargo(),
            &["test", "--doc", "--manifest-path", &manifest.to_string_lossy(), "--", "--list", "--format", "terse"],
            top,
            &[("CARGO_TARGET_DIR".into(), self.target_dir.display().to_string())],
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

/// Use the same target and toolchain as the traced compilation under the scratch home.
pub(super) fn environment(build: &CargoBuild) -> Vec<(String, String)> {
    let mut env = super::rebuild::build_env();
    env.push(("CARGO_TARGET_DIR".into(), build.target_dir.display().to_string()));
    env
}

/// Only Cargo itself may handle its bookkeeping. A doctest reading the same file still refuses.
pub(super) fn bookkeeping(outputs: &super::artifacts::Artifacts, trace: &cjin_execution::TraceInputs, launched: &Path, target: &Path, path: &Path, file: &Path) -> bool {
    if launched != super::snapshot::resolved(Path::new(&cargo())) {
        return false;
    }
    let debug = target.join("debug");
    let locks = [".cargo-lock", ".cargo-artifact-lock", ".cargo-build-lock"];
    let unit_state = file.strip_prefix(debug.join("build")).ok()
        .and_then(|rel| rel.iter().nth(2)).is_some_and(|name| name == "fingerprint" || name == "run");
    let stat = trace.kinds.get(path) == Some(&cjin_rows::STAT);
    let probe = stat && file.is_dir();
    let symbols = stat && file.extension().is_some_and(|s| s == "dSYM")
        && outputs.files.contains_key(&file.with_extension(""));
    let search = file.is_dir() && outputs.files.keys().any(|out| out.starts_with(file))
        && (probe || outputs.files.keys().any(|out| out.parent() == Some(file)));
    if !symbols && !search && !probe && !unit_state && file != target.join(".rustc_info.json")
        && !file.starts_with(debug.join(".fingerprint")) && !locks.iter().any(|name| file == debug.join(name)) {
        return false;
    }
    let mut found = false;
    for process in trace.processes.values().filter(|p| p.paths.contains_key(path)) {
        match process.image.file_stem().and_then(|s| s.to_str()) {
            Some("cargo") => {}
            Some("rustdoc" | "rustc") if search => {}
            _ => return false,
        }
        found = true;
    }
    found
}
