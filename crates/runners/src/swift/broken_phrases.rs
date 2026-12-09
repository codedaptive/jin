//! `BROKEN_PHRASES`: the swift runner's phrases that mean a run broke.
//!
//! Sibling unit tests in `broken_phrases_tests.rs` pin the resolution-failure phrase; `swift_verdict_tests.rs`
//! proves that a line with the SwiftPM-waiting phrase breaks the run.

/// SwiftPM's and its tools' phrases that mean a run said nothing about the code, matched by `find_broken` ignoring
/// case.
pub const BROKEN_PHRASES: &[&str] = &[
    // The disk filled: the build or a test could not write.
    "No space left on device",
    // Another SwiftPM holds the package's build folder, so this one waited on it rather than ran.
    "Another instance of SwiftPM is already running using",
    // The dependencies would not resolve or fetch, so nothing was built.
    "Dependencies could not be resolved",
    "Failed to clone repository",
    "Couldn’t fetch updates from remote repositories",
    // The network failed while fetching a dependency (git's `fatal: unable to access '<url>'`, curl's and
    // Foundation's wordings).
    "Could not resolve host",
    "The Internet connection appears to be offline",
    "fatal: unable to access",
];
