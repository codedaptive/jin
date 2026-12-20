use crate::SystemProcesses;

#[derive(Default)]
pub(crate) struct Family<P = SystemProcesses> {
    pub(crate) procs: P,
    pub(crate) root: crate::RootBirth,
    pub(crate) seen: std::collections::BTreeMap<u32, std::time::SystemTime>,
}
