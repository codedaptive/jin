use crate::listing_settlement::listing_settlement;
use cjin_rows::WatchMode;

macro_rules! mode_case {
    ($name:ident, $mode:ident, $expected:literal) => {
        #[test]
        fn $name() {
            assert_eq!(listing_settlement(WatchMode::$mode), $expected);
        }
    };
}

mode_case!(off_saves_directly, Off, false);
mode_case!(legacy_saves_directly, Legacy, false);
mode_case!(files_stages_listings, Files, true);
mode_case!(directories_stages_listings, Directories, true);
