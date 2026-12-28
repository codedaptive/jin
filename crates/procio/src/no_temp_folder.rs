#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoTempFolder {
    pub folder: std::path::PathBuf,
    pub kind: std::io::ErrorKind,
    pub message: String,
}
