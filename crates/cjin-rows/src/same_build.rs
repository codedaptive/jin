use crate::build_id::is_build_id;

pub fn same_build(recorded: Option<&str>, running: Option<&str>) -> bool {
    recorded == running && recorded.is_some_and(readable)
}

fn readable(line: &str) -> bool {
    line.strip_prefix("cjin ")
        .and_then(|body| body.strip_suffix(')'))
        .and_then(|body| body.rsplit_once(" ("))
        .is_some_and(|(version, id)| !version.is_empty() && is_build_id(id))
}

#[cfg(test)]
#[path = "same_build_tests.rs"]
mod tests;
