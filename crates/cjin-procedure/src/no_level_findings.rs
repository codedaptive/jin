use crate::scope::Scope;
use std::collections::BTreeSet;

pub(crate) fn no_level_findings(scope: &Scope, undeclared: &BTreeSet<String>, held: &BTreeSet<String>) -> Vec<String> {
    let mut findings = Vec::new();
    let mut quiet = 0;
    for file in undeclared.union(held).filter(|f| scope.admits(f, None)) {
        if cjin_nodes::undeclared_levels(&scope.tree, scope.zone_of(file).as_deref()).is_empty() {
            findings.push(format!("{file} declares no level and lies in no zone, and jin.toml's levels have no level \
                above the zones, so it has no level to run at and is left out."));
        } else if undeclared.contains(file) && !scope.touches(file) {
            quiet += 1;
        }
    }
    if quiet > 0 {
        findings.push(format!("{quiet} test files declare no level; the change does not reach them."));
    }
    findings
}
