use cjin_rows::WatchMode;

pub(crate) fn listing_settlement(mode: WatchMode, plan: bool) -> bool {
    match mode {
        WatchMode::Files | WatchMode::Directories => !plan,
        WatchMode::Off | WatchMode::Legacy => false,
    }
}
