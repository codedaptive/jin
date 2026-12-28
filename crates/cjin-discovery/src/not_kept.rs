use crate::Refused;

impl Refused {
    pub fn not_kept(&self, source: &str, kind: &str) -> bool {
        !self.visited.iter().any(|root| root == source)
            || self.stopped.as_ref().is_some_and(|(root, _, _)| root == source)
            || self.unkept_root(source)
            || self.faulted.iter().any(|(root, _)| root == source)
            || self.tracer_faulted.iter().any(|root| root == source)
            || self.failed.iter().any(|root| root == source)
                && (kind == "swift" || !self.seen.iter().any(|root| root == source))
    }
}
