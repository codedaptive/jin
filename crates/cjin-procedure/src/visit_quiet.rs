use crate::scope::Scope;
use crate::{Ask, World};
use cjin_cases::TestCase;

pub(crate) fn visit_quiet(
    world: &World, ask: &Ask, scope: &mut Scope, candidates: Vec<String>, quiet: &[String],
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
    let visit: Vec<_> = quiet.iter().filter(|zone| {
        if unsettled.iter().any(|case| scope.near(zone, case)) {
            failing += 1;
            return true;
        }
        open.iter().any(|case| scope.near(zone, case))
    }).collect();
    if failing > 0 {
        findings.push(format!(
            "{failing} zones with no changed file hold a stored result that is not a pass; they are visited, so a failure that still \
             answers for their code is checked."
        ));
    }
    scope.zones = candidates.into_iter().filter(|id| scope.zones.contains(id) || visit.contains(&id)).collect();
    scope.root |= !scope.repo_levels.is_empty() && (!unsettled.is_empty() || !open.is_empty());
    Ok(quiet.len() - visit.len())
}
