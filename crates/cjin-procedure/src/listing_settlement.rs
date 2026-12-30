use cjin_rows::WatchMode;

pub(crate) fn listing_settlement(mode: WatchMode) -> bool {
    match mode {
        WatchMode::Files | WatchMode::Directories => true,
        WatchMode::Off | WatchMode::Legacy => false,
    }
}
