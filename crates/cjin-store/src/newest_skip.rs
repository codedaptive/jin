use crate::Observation;

pub(crate) fn newest_skip<'a>(kept: &mut Vec<&'a Observation>, skips: Vec<&'a Observation>) -> Option<&'a Observation> {
    let skip = skips.into_iter().min_by(|a, b| b.time.cmp(&a.time).then_with(|| a.id.cmp(&b.id)))?;
    kept.retain(|observation| observation.outcome != "pass" || observation.time > skip.time);
    Some(skip)
}
