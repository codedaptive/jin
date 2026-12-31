use crate::ToolFault;

impl ToolFault {
    pub fn no_home(entry: &str) -> (Self, String) {
        let var = crate::home_var(cfg!(windows));
        (
            Self::new("no-home", format!("{var} set to your home folder, or the path written as an absolute path, then the same command")),
            format!("Jin was started with no home folder, so the declared outside path {entry} cannot be resolved"),
        )
    }
}
