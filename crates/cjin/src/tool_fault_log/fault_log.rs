pub(crate) trait FaultLog {
    fn append(&self, line: &str) -> std::io::Result<()>;
}
