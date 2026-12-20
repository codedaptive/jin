use crate::set_working_folders::WORKING_FOLDERS;

pub fn working_folder_limit() -> usize {
    WORKING_FOLDERS.get().copied().unwrap_or(8)
}

#[cfg(test)]
#[path = "working_folder_limit_tests.rs"]
mod tests;
