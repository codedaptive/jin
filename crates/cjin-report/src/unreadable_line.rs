use crate::dependents_ending::dependents_ending;
use crate::UnreadableKind;
use std::collections::BTreeSet;

pub fn unreadable_line(kind: &UnreadableKind, file: &str, tests: &BTreeSet<String>) -> String {
    let ending = dependents_ending(tests);
    match kind {
        UnreadableKind::Uncollected => format!("{file} is unreadable, so its tests are unknown and none of them run{ending}"),
        UnreadableKind::Product => format!("{file} is unreadable, so Jin cannot tell whether it changed{ending}"),
        UnreadableKind::TestFile => format!("{file} is unreadable (a FIFO, a socket or a device, a folder, or a file Jin may not read), so Jin cannot tell \
            whether it declares a level, and its tests run as undeclared tests{ending}"),
    }
}
