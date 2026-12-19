use crate::ListingError;

pub fn left_out_listing(root: &str, path: &str) -> ListingError {
    let root = if root.is_empty() { "." } else { root };
    ListingError::Pending {
        message: format!("{root} is left out of this folder ({path} is not on disk), so its tests are left out (rule 4.9)."),
        tracer_fault: false,
        tests: Vec::new(),
    }
}
