pub(crate) trait ProcessTable {
    fn table(&self) -> Vec<(u32, u32)>;
    fn live(&self, pid: u32) -> Option<procio::LiveProcess>;
    #[cfg(unix)]
    fn signal(&self, pid: u32, signal: i32);
}
