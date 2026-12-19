use super::ProveArgs;
use cjin_report::Report;

pub(super) fn repeat_line(args: &ProveArgs, report: &Report) -> String {
    let count = if report.total_unknown {
        "how many tests are left to run is not yet known; ".to_owned()
    } else if report.remaining > 0 {
        format!("{} tests are left to run; ", report.remaining)
    } else {
        String::new()
    };
    let words: Vec<String> = args.words.iter().map(|word| {
        if word.contains(char::is_whitespace) { format!("{word:?}") } else { word.clone() }
    }).collect();
    format!("{count}repeat: cjin prove {}", words.join(" "))
}
