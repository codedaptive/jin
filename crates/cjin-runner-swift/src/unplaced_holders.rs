use crate::{Kept, Target};

pub(crate) fn unplaced_holders(saved: Option<&Kept>, target: &Target, present: impl Fn(&str) -> bool) -> Kept {
    let holders: Vec<String> = saved.into_iter().flat_map(|s| &s.holders)
        .filter(|f| target.holds(f) && present(f)).cloned().collect();
    Kept {
        holders: if holders.is_empty() { target.files.clone() } else { holders },
        file: saved.and_then(|s| s.file.as_ref()).filter(|f| target.declares(f) && present(f)).cloned()
            .or_else(|| crate::sole_source::sole_source(None, target)),
    }
}

#[cfg(test)]
#[path = "unplaced_holders_tests.rs"]
mod tests;
