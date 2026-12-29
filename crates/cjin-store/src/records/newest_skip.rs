use crate::Observation;

pub(crate) fn newest_skip(skips: Vec<&Observation>) -> Option<&Observation> {
    skips.into_iter().min_by(|a, b| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)))
}

#[cfg(test)]
#[path = "newest_skip_tests.rs"]
mod tests;
