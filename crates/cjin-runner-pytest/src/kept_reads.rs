use cjin_rows::Row;

pub(crate) fn kept_reads(
    parsed_rows: Option<Vec<Row>>, exited: bool, unseen: bool, untracked: bool,
) -> Option<Vec<Row>> {
    parsed_rows.filter(|_| exited && !unseen && !untracked)
}

#[cfg(test)]
#[path = "kept_reads_tests.rs"]
mod tests;
