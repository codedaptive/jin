use crate::results::filter;
use cjin_runner::NAMES_PER_LIST;

pub(crate) fn filter_args(ids: &[String]) -> Vec<String> {
    let mut args = Vec::new();
    for group in ids.chunks(NAMES_PER_LIST) {
        args.push("--filter".into());
        args.push(group.iter().map(|id| filter(id)).collect::<Vec<_>>().join("|"));
    }
    args
}

#[cfg(test)]
#[path = "filter_args_tests.rs"]
mod tests;
