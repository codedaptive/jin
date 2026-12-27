use cjin_discovery::Refused;

pub(crate) fn whole_listings(refused: &Refused) -> Vec<String> {
    refused.visited.iter().filter(|source| {
        !refused.failed.contains(source) && !refused.tracer_faulted.contains(source)
            && !refused.unkept.iter().any(|(root, _, _)| root == *source)
    }).cloned().collect()
}
