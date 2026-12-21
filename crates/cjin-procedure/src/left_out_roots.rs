use crate::scope::Scope;
use crate::select::Selection;
use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

pub(crate) fn left_out_roots(
    scope: &Scope, runners: &[RunnerConfig], id: &str, level: &str, picked: &Selection, left: &mut BTreeSet<String>, findings: &mut Vec<String>,
) {
    for runner in runners {
        for root in &runner.roots {
            for target in crate::targets::targets(scope, id, runner, &root.path, picked).1 {
                left.insert(format!("{}:{target}", runner.name));
                let line = format!("{}:{target} was not listed: this folder leaves it out, so {id} {level} gets no receipt.", runner.name);
                if !findings.contains(&line) {
                    findings.push(line);
                }
            }
        }
    }
}
