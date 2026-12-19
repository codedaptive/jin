use crate::{holders, manifest_hash, place_listed, shown, Package, PackageError, Swift, Target};
use cjin_cases::{path_within, RunnerConfig};
use cjin_rows::WT;
use cjin_runner::{Discovery, ListingError};

impl Swift<'_> {
    pub(crate) fn listing(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let package = self.package(runner, root).map_err(|error| match error {
            PackageError::Missing(text) | PackageError::Failed(text) => ListingError::from(text),
            PackageError::LeftOut { root, path } => cjin_runner::left_out_listing(&root, &path),
        })?;
        let targets: Vec<Target> = package.targets.iter()
            .filter(|t| t.test && (path_within(root, &t.folder) || path_within(&t.folder, root))).cloned().collect();
        let mut rows = vec![self.ctx.evaluator.now(WT, &cjin_cases::path_join(&package.root, "Package.swift"))];
        let pending = |message: String| ListingError::Pending { message, tracer_fault: false, tests: Vec::new() };
        if targets.is_empty() {
            return Ok(Discovery { rows, tests: Vec::new(), ignored: Vec::new() });
        }
        self.build(runner, &package, "listing-timeout")?;
        let swift = self.swift(Some(runner));
        let listed = self.listed_now(&swift, &self.scratch(&package.root).map_err(pending)?, &package.root)
            .map_err(|e| if e.starts_with("4:") { ListingError::Fatal(e) } else { pending(e) })?;
        let ours = listed_ids(&package, &targets, &listed).map_err(pending)?;
        let (tests, new_holders, failed) = place_listed::place_listed(self.available_ting(), &runner.name, root, &targets, &ours);
        if let Some(error) = failed {
            let _ = self.ting_failed.set(error);
        }
        if !self.planning {
            let folders: Vec<String> = targets.iter().map(|t| t.folder.clone()).collect();
            holders::save(self.ctx.state, &package.root, &manifest_hash(self.ctx.evaluator.top(), &package.root), &folders, &new_holders);
        }
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).extend(new_holders);
        for target in &targets {
            rows.extend(self.covered(&swift, &package, &target.name).map_err(pending)?);
            rows.extend(self.listed(target));
        }
        rows.push(self.ctx.evaluator.now(cjin_rows::DECL, "platform"));
        rows.sort();
        rows.dedup();
        if let Some(file) = self.build_started(&package.root)
            .and_then(|started| self.ctx.evaluator.changed_since(&rows, started))
        {
            return Err(ListingError::changed(format!(
                "{file} changed during the Swift listing of {}", shown(&package.root)
            )));
        }
        Ok(Discovery { rows, tests, ignored: Vec::new() })
    }
}

fn listed_ids<'a>(package: &Package, targets: &'a [Target], listed: &'a str) -> Result<Vec<(&'a str, &'a Target)>, String> {
    let all_tests: Vec<&Target> = package.targets.iter().filter(|t| t.test).collect();
    let mut unplaced = Vec::new();
    let mut ours: Vec<(&str, &Target)> = Vec::new();
    for id in listed.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let module = id.split(['.', '/']).next().unwrap_or(id);
        if !all_tests.iter().any(|t| t.module == module) {
            unplaced.push(format!(
                "{id}: swift test list named it, but no test target of {} has the module {module}, so Jin cannot tell \
                 whose test it is and the listing is incomplete.", shown(&package.root)
            ));
            continue;
        }
        if let Some(target) = targets.iter().find(|t| t.module == module) {
            ours.push((id, target));
        }
    }
    if !unplaced.is_empty() {
        return Err(unplaced.join("\n"));
    }
    Ok(ours)
}
