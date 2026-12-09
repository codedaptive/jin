// The resolution failure is written from what SwiftPM prints when a dependency's required versions cannot be met;
// the failing run is XCTest's output for one failed assertion.

use super::BROKEN_PHRASES;
use crate::broken::find_broken;
use crate::text::RunLog;

const UNRESOLVED: &str = "Fetching https://github.com/apple/swift-argument-parser\n\
Computing version for https://github.com/apple/swift-argument-parser\n\
error: Dependencies could not be resolved because root depends on 'swift-argument-parser' 1.9.0..<2.0.0.\n\
'swift-argument-parser' 1.9.0..<2.0.0 cannot be used because no versions of 'swift-argument-parser' match the \
requirement 1.9.0..<2.0.0 and root depends on 'swift-argument-parser' 1.9.0..<2.0.0.\n";

const TEST_FAILED: &str = "Building for debugging...\n\
Build complete! (1.20s)\n\
Test Suite 'All tests' started at 2026-12-09 05:00:00.000.\n\
Test Case '-[AdderTests.AdderTests testAdds]' started.\n\
/tmp/adder/Tests/AdderTests/AdderTests.swift:6: error: -[AdderTests.AdderTests testAdds] : \
XCTAssertEqual failed: (\"3\") is not equal to (\"4\")\n\
Test Case '-[AdderTests.AdderTests testAdds]' failed (0.001 seconds).\n\
Executed 1 test, with 1 failure (0 unexpected) in 0.001 (0.001) seconds\n";

#[test]
fn broken_phrases_name_a_dependency_that_would_not_resolve_and_not_a_failed_test() {
    let rows: [(&str, &str, Option<&str>); 2] = [
        (
            "a dependency that would not resolve",
            UNRESOLVED,
            Some(
                "error: Dependencies could not be resolved because root depends on \
                 'swift-argument-parser' 1.9.0..<2.0.0.",
            ),
        ),
        ("a failed test", TEST_FAILED, None),
    ];
    for (case, output, want) in rows {
        let found = find_broken(RunLog::text(output).plain_lines(), BROKEN_PHRASES, &[]);
        assert_eq!(found.as_deref(), want, "{case}");
    }
}
