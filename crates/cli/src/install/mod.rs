//! `tensile install` and `uninstall`: the harnesses, the machine as input (`InstallHost`), the install paths, the
//! plan and its record, the skill text, and each verb's answer; the pure plan in plan/, the disk steps in disk/.

mod disk;
mod harness;
mod harness_all;
mod harness_folder;
mod harness_from_name;
mod harness_name;
mod harness_skill_file;
mod install_answer;
mod install_host;
mod install_host_real;
mod install_paths;
mod install_paths_under;
mod install_plan;
mod install_reply;
mod leftover_folders_next;
mod package_prefixes;
mod plan;
mod record_entry;
mod skill_text;
mod uninstall_answer;
mod unrecorded_next;

#[cfg(test)]
mod harness_all_tests;
#[cfg(test)]
mod harness_folder_tests;
#[cfg(test)]
mod harness_from_name_tests;
#[cfg(test)]
mod harness_name_tests;
#[cfg(test)]
mod harness_skill_file_tests;
#[cfg(test)]
mod install_host_real_tests;
#[cfg(test)]
mod install_paths_under_tests;
#[cfg(test)]
mod install_reply_tests;
#[cfg(test)]
mod leftover_folders_next_tests;
#[cfg(test)]
mod skill_text_tests;
#[cfg(test)]
mod unrecorded_next_tests;

pub use harness::Harness;
pub use install_answer::install_answer;
pub use install_host::InstallHost;
pub use install_paths::InstallPaths;
pub use install_plan::InstallPlan;
pub use package_prefixes::PACKAGE_PREFIXES;
pub use plan::pick_harnesses;
pub use record_entry::RecordEntry;
pub use skill_text::SKILL_TEXT;
pub use uninstall_answer::uninstall_answer;

use disk::{
    apply_install, apply_uninstall, detect_harnesses, make_dirs, read_record_text, tn_owner, write_through_temp,
};
use plan::{
    bin_on_path, choose_targets, parse_record, plan_install, record_text, uninstall_order, unrecordable_path,
};
