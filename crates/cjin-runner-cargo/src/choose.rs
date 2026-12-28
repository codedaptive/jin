use super::Cargo;
use cjin_cases::{path_within, TestCase, TestKind};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn choose(&self, case: &TestCase, files: &BTreeSet<String>, strict: bool) -> Result<Option<String>, cjin_runner::StepFault> {
        if strict {
            return Ok(self.guess(case)?.filter(|guess| files.contains(guess)));
        }
        if files.len() <= 1 {
            return Ok(files.iter().next().cloned());
        }
        if let Some(guess) = self.guess(case)?.filter(|g| files.contains(g)) {
            return Ok(Some(guess));
        }
        let folder = self.target_source(case)?.and_then(|s| s.rsplit_once('/').map(|(dir, _)| dir.to_string()));
        let near: Vec<&String> = files.iter().filter(|f| folder.as_ref().is_some_and(|dir| path_within(dir, f))).collect();
        if near.len() == 1 {
            return Ok(Some(near[0].clone()));
        }
        let TestKind::Cargo { name, .. } = &case.kind else { return Ok(None) };
        let modules: Vec<&str> = name.split("::").collect();
        let Some(holder) = modules.len().checked_sub(2).map(|at| modules[at]) else { return Ok(None) };
        let pool: Vec<&String> = if near.is_empty() { files.iter().collect() } else { near };
        let stem = |file: &str| file.trim_end_matches(".rs").trim_end_matches("/mod").rsplit('/').next().unwrap_or_default().to_string();
        let named: Vec<&&String> = pool.iter().filter(|f| stem(f) == holder).collect();
        Ok((named.len() == 1).then(|| (*named[0]).clone()))
    }
}
