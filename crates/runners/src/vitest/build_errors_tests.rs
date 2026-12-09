// samples/failed_suite.txt and samples/startup_error.txt are written from vitest 4.1.12's reporter source
// (printErrorsSummary's `Failed Suites`, the CLI's `Startup Error` banner): no recorded log has either.
// samples/failed_default.txt is real recorded vitest 4.1.11 output and samples/passed.txt real recorded 4.1.12
// output, colour codes kept.

use super::build_errors;
use crate::text::RunLog;

#[test]
fn the_first_errors_of_files_that_failed_to_load_or_a_start_that_failed() {
    let many: String = (1..=7)
        .map(|n| format!(" FAIL  src/f{n}.test.ts [ src/f{n}.test.ts ]\nSyntaxError: bad token {n}\n\n⎯⎯⎯⎯[{n}/7]⎯\n"))
        .collect();
    let rows: [(&str, &str, Option<Vec<&str>>); 6] = [
        (
            "two files that failed to load, one with a project label",
            include_str!("samples/failed_suite.txt"),
            Some(vec![
                "FAIL  src/broken.test.ts [ src/broken.test.ts ] Error: Failed to load url ./missing (resolved id: \
                 ./missing) in /tmp/app/src/broken.test.ts. Does the file exist?",
                "FAIL  |engine| src/parse.test.ts [ src/parse.test.ts ] SyntaxError: Unexpected token '}'",
            ]),
        ),
        ("a config that failed to load", include_str!("samples/startup_error.txt"), Some(vec![
            "Error: Cannot find module 'vitest-plugin-missing'",
        ])),
        ("failed tests are not a failed load", include_str!("samples/failed_default.txt"), None),
        ("a passing run", include_str!("samples/passed.txt"), None),
        (
            "two files sharing one error",
            " FAIL  src/a.test.ts [ src/a.test.ts ]\n FAIL  src/b.test.ts [ src/b.test.ts ]\nError: setup threw\n",
            Some(vec![
                "FAIL  src/a.test.ts [ src/a.test.ts ] Error: setup threw",
                "FAIL  src/b.test.ts [ src/b.test.ts ] Error: setup threw",
            ]),
        ),
        (
            "only the first five",
            &many,
            Some(vec![
                "FAIL  src/f1.test.ts [ src/f1.test.ts ] SyntaxError: bad token 1",
                "FAIL  src/f2.test.ts [ src/f2.test.ts ] SyntaxError: bad token 2",
                "FAIL  src/f3.test.ts [ src/f3.test.ts ] SyntaxError: bad token 3",
                "FAIL  src/f4.test.ts [ src/f4.test.ts ] SyntaxError: bad token 4",
                "FAIL  src/f5.test.ts [ src/f5.test.ts ] SyntaxError: bad token 5",
            ]),
        ),
    ];
    for (case, output, expected) in rows {
        let expected = expected.map(|errors| errors.into_iter().map(str::to_string).collect::<Vec<_>>());
        assert_eq!(build_errors(&RunLog::text(output)), expected, "{case}");
    }
}
