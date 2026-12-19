use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn listing_failed(&self, source: &str) -> Result<Option<String>, String> {
        crate::listing_failed::listing_failed(self.world.store, &self.scope.states, source)
    }
}
