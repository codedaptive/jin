use crate::SystemProcesses;

#[derive(Default)]
pub(crate) struct Family<P = SystemProcesses> {
    pub(crate) procs: P,
    pub(crate) root_born: Option<std::time::SystemTime>,
    pub(crate) seen: std::collections::BTreeMap<u32, std::time::SystemTime>,
}
