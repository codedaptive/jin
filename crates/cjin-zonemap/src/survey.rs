//! What one `cjin init` found.
use cjin_cases::ZoneConfig;
use std::collections::{BTreeMap, BTreeSet};

/// The zones (drafted now or declared), every file of the repository, for each zone the files outside it that use
/// one of its files directly (Ting's answer), the test files that declare a zone level with their level, Ting's notes
/// on its answers, the level words above the zones, what this run did to `jin.toml`, and the build units: each
/// unit's folder with the folders of the units it depends on, when its runner says (a cargo package does; a Python
/// package does not), every unit's name, every test file the runners list or Ting finds declared (`tests`), and for
/// each test file how many source files of its own zone it was measured to use directly (`own`: 0, 1, or 2 for two or
/// more, ruling 63).
#[derive(Debug, Clone, Default)]
pub struct Survey {
    pub zones: Vec<ZoneConfig>,
    pub files: Vec<String>,
    pub used: BTreeMap<String, BTreeSet<String>>,
    pub uncertain: BTreeMap<String, BTreeSet<String>>,
    pub zone_tests: BTreeMap<String, String>,
    pub notes: Vec<String>,
    pub above: Vec<String>,
    pub done: Vec<String>,
    pub units: Vec<(String, Option<Vec<String>>)>,
    /// Every build unit's name, by its folder.
    pub names: BTreeMap<String, String>,
    pub tests: BTreeSet<String>,
    /// Folders of build units declared as test-only targets (e.g., Swift `.testTarget`).
    pub test_units: BTreeSet<String>,
    /// The test files that already declare a level above the zones: their use of other zones needs no fix.
    pub above_tests: BTreeSet<String>,
    pub own: BTreeMap<String, usize>,
}
