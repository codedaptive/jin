//! Real `swift test` output captured on macOS with Swift 6.4.2 and SwiftPM's default build system (Swift Build,
//! with thin-space `[n / m]` progress lines). The swift runner reads output from either build system.

/// XCTest passing, failing and skipped; Swift Testing passing, a display-named test failing, a skipped one and a
/// three-row parameterized test whose row `n → 3` fails. Exit 1.
pub(super) const MIXED: &str = include_str!("testdata/mixed.out");
/// `MIXED`'s package with `--verbose`: each row prints its own end, display names add `(aka 'fn()')`. Exit 1.
pub(super) const MIXED_VERBOSE: &str = include_str!("testdata/mixed-verbose.out");
/// A test that does not compile: compiler errors, then `error: Build failed` and `error: fatalError`. Exit 1.
pub(super) const BUILD_FAILED: &str = include_str!("testdata/build-failed.out");
/// Everything passes; the two rows print only `started`. Exit 0.
pub(super) const PASS: &str = include_str!("testdata/pass.out");
/// `PASS`'s package with `--verbose`; the `TemporaryDirectory.*` paths on its first two lines are rewritten under
/// `/tmp/`. Exit 0.
pub(super) const PASS_VERBOSE: &str = include_str!("testdata/pass-verbose.out");
/// Only skipped tests, one XCTest and one Swift Testing. Exit 0.
pub(super) const SKIPS: &str = include_str!("testdata/skips.out");
/// A test target with no tests. Exit 0.
pub(super) const EMPTY: &str = include_str!("testdata/empty.out");
/// `MIXED`'s package with `--parallel`: XCTest prints `[i/n] Testing` lines and full output for its failure only.
/// Exit 1.
pub(super) const PARALLEL: &str = include_str!("testdata/parallel.out");
/// `PASS`'s package with `--parallel`: XCTest prints only its `[1/1] Testing` line; Swift
/// Testing prints its usual lines. Exit 0.
pub(super) const PARALLEL_PASS: &str = include_str!("testdata/parallel-pass.out");
/// `--filter nomatchatall`: no test matched. Exit 0.
pub(super) const FILTER_NO_MATCH: &str = include_str!("testdata/filter-3.out");
/// `swift test --disable-xctest --disable-swift-testing` with the default build system: neither test library ran,
/// and nothing followed `Build complete!`. Six build-queue wrapper lines before swift's output were cut. Exit 0.
pub(super) const NO_TEST_LINES: &str = include_str!("testdata/no-test-lines.out");
