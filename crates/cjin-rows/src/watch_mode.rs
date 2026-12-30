#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WatchMode {
    #[default]
    Off,
    Legacy,
    Files,
    Directories,
}
