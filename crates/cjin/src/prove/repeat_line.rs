use super::ProveArgs;
use cjin_report::Report;

pub(super) fn repeat_line(args: &ProveArgs, report: &Report) -> Option<String> {
    let count = if report.total_unknown || report.bound_left_unknown || !report.bound_left.roots.is_empty() {
        "how many tests are left to run is not yet known".to_owned()
    } else if report.remaining == 0 {
        return None;
    } else {
        format!("{} tests are left to run", report.remaining)
    };
    let words: Vec<String> = args.words.iter().map(|word| {
        if word.contains(char::is_whitespace) { format!("{word:?}") } else { word.clone() }
    }).collect();
    Some(format!("{count}; repeat: cjin prove {}", words.join(" ")))
}
