use super::libtest_args::libtest_args;
use std::ops::Range;

pub(crate) struct LibtestRun {
    pub cases: Range<usize>,
    pub args: Vec<String>,
}

pub(crate) fn measured(bytes: usize) -> usize {
    bytes + 1 + 8
}

pub(crate) fn libtest_runs(
    file: &str, names: &[&str], listed: Option<&[String]>, fixed: usize, limit: usize,
) -> (Vec<LibtestRun>, Option<String>) {
    let n = names.len();
    let args = libtest_args(names, listed);
    let available = limit.saturating_sub(fixed);
    if args.iter().map(|arg| measured(arg.len())).sum::<usize>() <= available {
        return (vec![LibtestRun { cases: 0..n, args }], None);
    }
    drop(args);
    let budget = available.saturating_sub(measured("--exact".len()));
    let mut runs = Vec::new();
    let mut start = 0;
    while start < n {
        let mut end = start + 1;
        let mut used = measured(names[start].len());
        while end < n && used + measured(names[end].len()) <= budget {
            used += measured(names[end].len());
            end += 1;
        }
        let cases = start..end;
        runs.push(LibtestRun { args: libtest_args(&names[cases.clone()], None), cases });
        start = end;
    }
    let k = runs.len();
    (runs, Some(format!("{file}: its cargo command line is longer than the platform allows, so its {n} tests ran as {k} runs.")))
}

#[cfg(test)]
#[path = "libtest_runs_tests.rs"]
mod tests;
