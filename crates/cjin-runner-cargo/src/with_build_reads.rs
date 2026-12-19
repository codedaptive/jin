use super::Cargo;

impl<'a> Cargo<'a> {
    pub fn with_build_reads(mut self, reads: &'a (dyn cjin_store::BuildReads + Sync)) -> Self {
        self.reads = Some(reads);
        self
    }
}
