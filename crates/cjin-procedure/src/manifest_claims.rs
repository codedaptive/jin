use crate::manifest_reason::manifest_reason;

pub(crate) fn manifest_claims(why: &[String], file: &str) -> bool {
    [Some(true), None].into_iter().filter_map(|builds| manifest_reason(builds, file)).any(|reason| why.contains(&reason))
}
