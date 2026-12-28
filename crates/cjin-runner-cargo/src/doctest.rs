use super::{cargo, no_wrappers::no_wrappers, Cargo, CargoBuild};
use std::path::Path;

impl CargoBuild {
    pub(super) fn doc_names(&self, runner: &Cargo, root: &str) -> Result<Vec<String>, cjin_runner::StepFault> {
        if let Some(names) = &self.doctests {
            return Ok(names.clone());
        }
        let top = runner.ctx.evaluator.top();
        let manifest = top.join(root).join("Cargo.toml");
        let manifest = manifest.to_string_lossy();
        let mut args = vec!["test", "--doc", "--manifest-path", &manifest];
        let locked = runner.locked(&self.workspace);
        if locked {
            args.push("--locked");
        }
        args.extend(["--", "--list", "--format", "terse"]);
        let mut all = no_wrappers();
        all.extend(environment(runner, self)?);
        let command = cjin_runner::cmd(&cargo(), &args, top, &all);
        let out = cjin_runner::run_listing(&command, "listing-timeout", &runner.bound_faults, root)
            .map_err(|e| super::workspace_run_fault::workspace_run_fault(top, locked, e, std::time::Instant::now()))?;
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

pub(super) fn environment(runner: &Cargo, build: &CargoBuild) -> Result<Vec<(String, String)>, cjin_runner::StepFault> {
    let mut env = super::rebuild::build_env(runner)?;
    env.push(("CARGO_TARGET_DIR".into(), build.target_dir.display().to_string()));
    Ok(env)
}

pub(super) fn bookkeeping(outputs: &super::artifacts::Artifacts, trace: &cjin_execution::TraceInputs, launched: &Path, target: &Path, path: &Path, file: &Path) -> bool {
    if launched != cjin_runner::resolved(Path::new(&cargo())) {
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
