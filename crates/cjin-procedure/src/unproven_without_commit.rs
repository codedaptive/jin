use crate::late_ending::late_ending;
use crate::no_receipt::NO_RECEIPT;
use crate::not_proven::not_proven;
use crate::prove_next::prove_next;
use crate::read_asked_nodes::read_asked_nodes;
use crate::World;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind as RunStop};

pub(crate) fn unproven_without_commit(
    world: &World, level: &str, zone: Option<&str>, report: &mut Report,
) -> Result<(), RunFault> {
    let asked = match read_asked_nodes(world, level, zone) {
        Err(RunFault::Stopped(RunStop::Ended | RunStop::Refused, _)) => None,
        read => Some(read?),
    };
    let Some(asked) = asked.filter(|_| !cjin_runner::stop_requested()) else {
        report.told = true;
        late_ending(report, false);
        return Ok(());
    };
    let mut mark = |id: &str, word: &str| {
        not_proven(report, id, word, NO_RECEIPT, &prove_next(word));
    };
    for id in &asked.candidates {
        for word in &asked.zone_levels {
            mark(id, word);
        }
    }
    for word in &asked.repo_levels {
        mark(ROOT, word);
    }
    report.exit = 1;
    Ok(())
}
