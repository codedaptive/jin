use crate::WatchMode;
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TableWatchMode {
    #[default]
    Off,
    Files,
    Directories,
}

impl From<TableWatchMode> for WatchMode {
    fn from(mode: TableWatchMode) -> Self {
        match mode {
            TableWatchMode::Off => Self::Off,
            TableWatchMode::Files => Self::Files,
            TableWatchMode::Directories => Self::Directories,
        }
    }
}
