/// cargo's phrases that mean a run said nothing about the code, matched by `find_broken` ignoring case.
pub const BROKEN_PHRASES: &[&str] = &[
    // The disk filled: the build or a test could not write.
    "No space left on device",
    // Another build holds the build folder or the package cache, so this one waited rather than ran.
    "Blocking waiting for file lock",
    // The dependencies would not resolve.
    "failed to select a version for",
    "no matching package named",
    "failed to load source for dependency",
    // The network failed while fetching the index or a crate.
    "failed to download",
    "spurious network error",
    "Could not resolve host",
    "network failure",
    "failed to update registry",
];
