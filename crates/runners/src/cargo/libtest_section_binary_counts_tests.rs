use std::collections::HashMap;

use super::libtest_section::LibtestSection;
use crate::text::RunLog;

#[test]
fn binary_counts_total_every_stretch_with_a_summary() {
    let rows = [
        (
            "copies' counts stay out",
            "running 3 tests\nrunning 1 test\ntest result: ok. 1 passed; 0 failed;\n\
             test result: ok. 3 passed; 0 failed;",
            HashMap::from([(String::new(), (3, 0))]),
        ),
        (
            "process cap",
            super::read_tests_tests::PROCESS_CAP,
            HashMap::from([("ccvcslib-98b3ecf38abb81c2 unittests src/lib.rs".into(), (449, 0))]),
        ),
        (
            "before any header",
            "test result: ok. 3 passed; 0 failed;",
            HashMap::from([(String::new(), (3, 0))]),
        ),
        (
            "separate binaries",
            "--- STDOUT: k a ---\ntest result: ok. 2 passed; 0 failed;\n\
             --- STDOUT: j b ---\ntest result: FAILED. 1 passed; 2 failed;",
            HashMap::from([("k".into(), (2, 0)), ("j".into(), (1, 2))]),
        ),
        (
            "child and parent plus another stretch",
            "--- STDOUT: k a ---\ntest result: ok. 1 passed; 0 failed;\n\
             test result: FAILED. 4 passed; 1 failed;\n\
             --- STDOUT: k b ---\ntest result: FAILED. 2 passed; 1 failed;",
            HashMap::from([("k".into(), (7, 2))]),
        ),
        (
            "retry included",
            "--- TRY 1 STDOUT: k t ---\ntest result: FAILED. 0 passed; 1 failed;\n\
             --- STDOUT: k u ---\ntest result: ok. 1 passed; 0 failed;",
            HashMap::from([("k".into(), (1, 1))]),
        ),
        ("no summary", "--- STDOUT: k a ---\ntest a ... ok", HashMap::new()),
    ];
    for (label, output, expected) in rows {
        assert_eq!(LibtestSection::binary_counts(&RunLog::text(output)), expected, "{label}");
    }
}
