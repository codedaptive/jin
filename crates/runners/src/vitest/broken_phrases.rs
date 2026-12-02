/// vitest's phrases that mean a run said nothing about the code, matched by `find_broken` ignoring case.
pub const BROKEN_PHRASES: &[&str] = &[
    // The disk filled: vitest or a test could not write.
    "No space left on device",
    "ENOSPC",
    // The process ran out of file handles.
    "EMFILE: too many open files",
    // vitest's worker pool could not start its workers, so the tests never ran.
    "[vitest-pool]: Timeout starting",
    "[vitest-pool]: Failed to start",
    // The package runner found no vitest to run: npx and npm exec print "could not determine executable to run";
    // yarn 1 prints `error Command "vitest" not found.` when the project has no script or bin of that name.
    "could not determine executable to run",
    "Command \"vitest\" not found",
    // The network failed while the package runner fetched a package.
    "npm ERR! network",
    "npm error network",
    "getaddrinfo EAI_AGAIN",
];
