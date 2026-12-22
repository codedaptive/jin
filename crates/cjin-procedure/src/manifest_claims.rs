use crate::manifest_reason::manifest_reason;

pub(crate) fn manifest_claims<'a>(why: &'a [String], files: &'a [String]) -> impl Iterator<Item = &'a String> + 'a {
    files.iter().filter(move |file| {
        [Some(true), None].into_iter().filter_map(|builds| manifest_reason(builds, file)).any(|reason| why.contains(&reason))
    })
}
