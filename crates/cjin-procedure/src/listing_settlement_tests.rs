use crate::listing_settlement::listing_settlement;
use cjin_rows::WatchMode;

macro_rules! mode_case {
    ($name:ident, $mode:ident, $plan:literal, $expected:literal) => {
        #[test]
        fn $name() {
            assert_eq!(listing_settlement(WatchMode::$mode, $plan), $expected);
        }
    };
}

mode_case!(off_saves_directly, Off, false, false);
mode_case!(legacy_saves_directly, Legacy, false, false);
mode_case!(files_stages_listings, Files, false, true);
mode_case!(directories_stages_listings, Directories, false, true);
mode_case!(files_plan_skips_settlement, Files, true, false);
mode_case!(directories_plan_skips_settlement, Directories, true, false);
