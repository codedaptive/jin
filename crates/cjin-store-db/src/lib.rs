mod calls;
mod line;
mod observation_reads;
mod observed;
mod opening;
mod pruning;
mod reads;
mod support;
mod walk;
mod writes;
use {ccsrv_db::Db, cjin_store::Deadline};
pub use {opening::open_store::open_store, opening::repo_folder_name::repo_folder_name, opening::store_path::store_path};
pub struct Database(
    Db, Option<String>, Deadline, cjin_store::Latch, ccsrv_db::OpenMode, Option<cjin_store::SetAside>,
    std::sync::Mutex<cjin_store::CallState>, std::sync::Mutex<Vec<calls::unmet::Unmet>>, cjin_store::RunnerKinds,
    std::sync::Mutex<cjin_store::PendingRuns>,
);
