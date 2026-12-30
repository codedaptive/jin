use std::path::PathBuf;

pub(super) enum NativeEvent {
    Ignored,
    Lost,
    Paths { paths: Vec<PathBuf>, named: bool },
}
