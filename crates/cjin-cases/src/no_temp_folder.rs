use crate::{ToolFault, NO_TEMP_FOLDER};

impl ToolFault {
    pub fn no_temp_folder(folder: &std::path::Path, error: &std::io::Error) -> (Self, String) {
        (
            Self::new(NO_TEMP_FOLDER, "The same command once the temporary folder is one Jin can write"),
            format!("Jin cannot make a scratch home in the temporary folder {}: {error}", folder.display()),
        )
    }
}
