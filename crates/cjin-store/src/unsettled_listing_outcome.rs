use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsettledListingOutcome<'a> {
    Listed {
        tests: &'a [String],
        ignored: &'a [String],
        needs_features: Option<&'a BTreeMap<String, String>>,
        test_files: &'a [(String, String)],
    },
    Failed {
        failure: &'a str,
    },
}
