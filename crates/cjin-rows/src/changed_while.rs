use crate::{tests_left, Ran};

pub fn changed_while(file: &str, ran: Ran) -> String {
    match ran {
        Ran::Listing { root, tests_left: [] } => {
            format!("{file} changed while {root}'s listing was built; {root} is not listed, and how many tests are left is not yet known.")
        }
        Ran::Listing { root, tests_left: tests } => format!("{file} changed while Listing {root} ran; {}.", tests_left(tests)),
        Ran::Test { id, tests_left: tests } => format!("{file} changed while {id} ran; {}.", tests_left(tests)),
    }
}
