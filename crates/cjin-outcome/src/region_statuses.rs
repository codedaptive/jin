use crate::entry_status::entry_status;
use crate::test_line::test_line;

pub(crate) fn region_statuses<'a>(lines: &'a [&'a str], test: usize) -> impl Iterator<Item = (usize, &'static str)> + 'a {
    lines.iter().enumerate().skip(test + 1).take_while(|(_, line)| !test_line(line))
        .filter_map(|(at, line)| entry_status(line).map(|kind| (at, kind)))
}

#[cfg(test)]
#[path = "region_statuses_tests.rs"]
mod tests;
