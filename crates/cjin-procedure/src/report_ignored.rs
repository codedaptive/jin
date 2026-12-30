use crate::prove::Run;
use cjin_report::Report;
use cjin_runner::RunFault;

pub(crate) fn report_ignored(run: &Run, report: &mut Report) -> Result<(), RunFault> {
    if run.ask.include_ignored {
        return Ok(());
    }
    let mut count = 0;
    for test in &run.ignored {
        for (id, level) in &run.order {
            if run.ignored_owner(test, id, level)?.is_some() {
                count += 1;
                break;
            }
        }
    }
    report.findings.extend(crate::ignored_line::ignored_line(count));
    Ok(())
}
