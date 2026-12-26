use crate::{distinct_reasons::distinct_reasons, unread::Unread};

pub(crate) fn unread_line(unread: &Unread) -> String {
    format!("{}: result Jin cannot read ({})", unread.test, distinct_reasons(&unread.groups()).join("; "))
}

#[cfg(test)]
#[path = "unread_line_tests.rs"]
mod tests;
