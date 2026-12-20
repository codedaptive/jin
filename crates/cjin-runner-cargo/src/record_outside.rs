use super::{program_owner::program_owner, Cargo};

impl Cargo<'_> {
    pub(super) fn record_outside<'b>(&self, program: &str, ids: impl IntoIterator<Item = &'b str>) -> bool {
        let Some(owner) = program_owner(program) else { return false };
        let mut outside = self.outside.lock().unwrap_or_else(|e| e.into_inner());
        let Some(programs) = outside.get_mut(owner) else { return false };
        programs.entry(program.into()).or_default().extend(ids.into_iter().map(str::to_owned));
        true
    }
}
