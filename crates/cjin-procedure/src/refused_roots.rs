use cjin_discovery::Refused;

pub(crate) fn refused_roots(refused: &Refused) -> Vec<String> {
    let stopped = refused.stopped.as_ref().map(|(source, _, _)| source);
    refused.visited.iter()
        .filter(|source| refused.failed.contains(source) || refused.tracer_faulted.contains(source))
        .filter(|source| !refused.unkept.iter().any(|(root, _, _)| root == *source))
        .filter(|source| Some(*source) != stopped).cloned().collect()
}
