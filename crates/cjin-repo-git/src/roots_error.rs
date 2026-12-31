use cjin_runner::RunFault;

pub(crate) fn roots_error(e: RunFault) -> RunFault {
    match e {
        RunFault::Stopped(..) => e,
        RunFault::Failed(ref text) if cjin_runner::passes_through(text) => e,
        RunFault::Failed(text) => RunFault::Failed(format!(
            "4:{text}; HEAD's history cannot be read\ntool fault: git; slower path: the same command once git answers"
        )),
    }
}
