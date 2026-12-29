use super::{cargo, no_wrappers::no_wrappers, Cargo, CargoBuild};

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
