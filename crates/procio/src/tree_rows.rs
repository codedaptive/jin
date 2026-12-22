use crate::process_row::ProcessRow;

pub(crate) fn tree_rows(initial: Option<&[ProcessRow]>, listed_at_once: bool) -> Option<&[ProcessRow]> {
    initial.filter(|_| listed_at_once)
}
