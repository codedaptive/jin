use cjin_report::ENDING_STARTS;

pub(crate) fn told_line(reason: &str, ended: usize) -> String {
    let runs = if ended == 1 { "run" } else { "runs" };
    let [told, _] = ENDING_STARTS;
    format!("{told}{ended} {runs} ended. Run the same command again to do the work. {reason}")
}
