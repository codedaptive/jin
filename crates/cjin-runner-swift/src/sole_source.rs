use crate::Target;

pub(crate) fn sole_source(holders: &[String], target: &Target) -> Option<String> {
    match holders.iter().filter(|f| target.declares(f)).collect::<Vec<_>>().as_slice() {
        [one] => Some((*one).clone()),
        _ => None,
    }
}

#[cfg(test)]
#[path = "sole_source_tests.rs"]
mod tests;
