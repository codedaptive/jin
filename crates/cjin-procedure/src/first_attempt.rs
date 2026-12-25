use crate::attempt::attempt;
use crate::attempt_state::AttemptState;
use crate::stop_of::stop_of;
use crate::wide_reason::TING;
use crate::{Ask, BoundedRows, World};
use cjin_discovery::MissingStore;
use cjin_report::{Report, StopKind};
use cjin_ting::NotReady;

pub(crate) fn first_attempt(
    waited: &Result<Result<(), NotReady>, String>, world: &World, missing: &MissingStore, bound: &BoundedRows,
    ask: &Ask, report: &mut Report, state: &mut AttemptState,
) -> Result<(), String> {
    match waited {
        Err(error) => match stop_of(error) {
            Some(StopKind::Bound) => {
                crate::bound_stop::bound_stop(world, state, error, 0, false, report);
                Ok(())
            }
            Some(StopKind::Told) => {
                crate::stop_ending::stop_ending(StopKind::Told, error, &[], 0, state.proved.stopped + 1, false, report);
                Ok(())
            }
            _ => Err(crate::git_fault::git_fault(error.clone())),
        },
        Ok(Err(NotReady::Missing)) => {
            if ask.full && !ask.because.is_empty() {
                report.findings.push(NotReady::Missing.to_string());
            } else {
                report.wide = Some("full set, Ting not installed".into());
            }
            report.add_slower_path(cjin_report::SlowerReason::TingNotReady, bound.now());
            attempt(world, missing, bound, ask, true, report, state)
        }
        Ok(Err(NotReady::StoppedAtBound)) => {
            crate::bound_stop::bound_stop(world, state, &crate::ting_wait_line::ting_wait_line(world.top), 0, false, report);
            Ok(())
        }
        Ok(Err(reason)) => Err(format!("{TING}{reason}")),
        Ok(Ok(())) => attempt(world, missing, bound, ask, false, report, state),
    }
}
