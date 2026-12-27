use crate::World;
use cjin_report::{BoundLeft, Report};

pub(crate) fn drain_faults_left(world: &World, report: &mut Report) {
    let stopped_at = cjin_discovery::work_stopped_at(
        report.remaining > 0 || report.total_unknown || report.bound_left != BoundLeft::default(),
    );
    crate::add_met_faults::add_met_faults(report,
        world.config.runners.iter().flat_map(|config| world.runners.runner(&config.kind).faults_left()),
        stopped_at);
    if report.exit != 1 {
        report.exit = cjin_report::finish::exit_code(report);
    }
}
