use crate::{BuildReads, FirstCommit, History, Inventories, Observations, Paths, Receipts, RegistrationIndex, SetAside};

pub trait Store: Receipts + BuildReads + Observations + RegistrationIndex + Paths + Inventories + History {
    fn set_aside(&self) -> Option<SetAside>;
    fn first_commit(&self) -> Result<FirstCommit, String>;
}
