use crate::scope::Scope;
use crate::{Ask, World};
use cjin_cases::TestCase;
use cjin_discovery::MissingStore;
use cjin_nodes::ROOT;

fn lost_result(world: &World, scope: &Scope, missing: &MissingStore, node: &str, levels: &[String]) -> Result<bool, String> {
    for level in levels {
        let receipt = crate::base_receipt::base_receipt(world, &scope.ancestors, node, level)?;
        if receipt.is_some_and(|r| !crate::holds::unstored(missing, &r).is_some_and(|gone| gone.is_empty())) {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(crate) fn visit_quiet(
    world: &World, missing: &MissingStore, ask: &Ask, scope: &mut Scope, candidates: Vec<String>, quiet: &[String],
    unsettled: &[TestCase], findings: &mut Vec<String>,
) -> Result<usize, String> {
    let open: Vec<TestCase> = if ask.include_ignored {
        let ignored = crate::ignored::stored_ignored(world)?.into_iter().collect();
        crate::without_pass::without_pass(world, ignored)?.iter()
            .filter_map(|test| world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner))).collect()
    } else {
        Vec::new()
    };
    let mut failing = 0;
    let mut lost = 0;
    let mut visit = Vec::new();
    for zone in quiet {
        if unsettled.iter().any(|case| scope.near(zone, case)) {
            failing += 1;
        } else if lost_result(world, scope, missing, zone, &scope.zone_levels)? {
            lost += 1;
        } else if !open.iter().any(|case| scope.near(zone, case)) {
            continue;
        }
        visit.push(zone);
    }
    if lost > 0 {
        findings.push(format!("{lost} zones with no changed file hold a receipt resting on a result that is no longer stored; they are visited."));
    }
    if failing > 0 {
        findings.push(format!(
            "{failing} zones with no changed file hold a stored result that is not a pass; they are visited, so a failure that still \
             answers for their code is checked."
        ));
    }
    scope.zones = candidates.into_iter().filter(|id| scope.zones.contains(id) || visit.contains(&id)).collect();
    if !scope.root && !scope.repo_levels.is_empty() {
        scope.root = !unsettled.is_empty() || !open.is_empty() || lost_result(world, scope, missing, ROOT, &scope.repo_levels)?;
    }
    Ok(quiet.len() - visit.len())
}
