pub trait FaultLog: Sync {
    fn log(&self, tool: &str, reason: &str, folder: &str, minutes_lost: f64);
}
