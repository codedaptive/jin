use super::Cargo;

impl<'a> Cargo<'a> {
    pub fn with_ting(mut self, ting: &'a (dyn cjin_ting::Ting + Sync)) -> Self {
        self.ting = Some(ting);
        self
    }
}
