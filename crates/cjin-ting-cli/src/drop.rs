impl Drop for crate::CliTing {
    fn drop(&mut self) {
        crate::join_syncs::join_syncs();
    }
}
