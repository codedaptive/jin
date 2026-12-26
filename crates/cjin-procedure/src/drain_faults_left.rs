use crate::World;
use cjin_report::Report;

pub(crate) fn drain_faults_left(world: &World, report: &mut Report, bound_cut: bool) {
    let stopped_at = crate::work_stopped_at::work_stopped_at(report.remaining > 0 || report.total_unknown || bound_cut);
    crate::add_met_faults::add_met_faults(report,
        world.config.runners.iter().flat_map(|config| world.runners.runner(&config.kind).faults_left()),
        stopped_at);
    if report.exit != 1 {
        report.exit = cjin_report::finish::exit_code(report);
    }
}
