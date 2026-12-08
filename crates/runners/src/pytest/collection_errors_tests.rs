use super::collection_errors;
use super::recorded_runs::*;
use crate::text::RunLog;

const MISSING_MODULE: &str = "ERROR test_b.py - ModuleNotFoundError: No module named 'tensile_no_such_module'";

#[test]
fn gives_the_first_collection_errors_one_line_each() {
    let six: String = (1..=6).map(|n| format!("ERROR tests/test_{n}.py - ImportError: {n}\n")).collect();
    let headers_only = COLLECTION_ERRORS_CONTINUED.replace("ERROR test_b.py\nERROR test_c.py\n", "");
    // (case, the output, the errors expected)
    let rows: Vec<(&str, String, Option<Vec<&str>>)> = vec![
        ("summary line, message from its section", COLLECTION_ERROR.to_string(), Some(vec![MISSING_MODULE])),
        (
            "two files, the second's last E line",
            COLLECTION_ERRORS_CONTINUED.to_string(),
            Some(vec![MISSING_MODULE, "ERROR test_c.py - SyntaxError: invalid syntax"]),
        ),
        (
            "headers alone, without a summary (-rN)",
            headers_only,
            Some(vec![MISSING_MODULE, "ERROR test_c.py - SyntaxError: invalid syntax"]),
        ),
        (
            "a summary line's own message is kept",
            "ERROR tests/pkg - ValueError: bad conftest\n".to_string(),
            Some(vec!["ERROR tests/pkg - ValueError: bad conftest"]),
        ),
        (
            "a summary line with no section and no message",
            "ERROR test_z.py\n".to_string(),
            Some(vec!["ERROR test_z.py"]),
        ),
        (
            "a header with no E line",
            "______ ERROR collecting test_z.py ______\nboom\n==== 1 error in 0.01s ====\n".to_string(),
            Some(vec!["ERROR collecting test_z.py"]),
        ),
        (
            "only the interrupted line",
            "!!!!!!!! Interrupted: 1 error during collection !!!!!!!!\n".to_string(),
            Some(vec!["Interrupted: 1 error during collection"]),
        ),
        (
            "the first five kept",
            six,
            Some(vec![
                "ERROR tests/test_1.py - ImportError: 1",
                "ERROR tests/test_2.py - ImportError: 2",
                "ERROR tests/test_3.py - ImportError: 3",
                "ERROR tests/test_4.py - ImportError: 4",
                "ERROR tests/test_5.py - ImportError: 5",
            ]),
        ),
        ("a test's setup error is not one", SETUP_ERROR_VERBOSE.to_string(), None),
        ("a failing run", ROWS_VERBOSE.to_string(), None),
        ("pytest crashed", INTERNAL_ERROR.to_string(), None),
        ("a printed ERROR word", "ERROR connecting\n".to_string(), None),
    ];
    for (case, output, expected) in rows {
        let expected = expected.map(|errors| errors.into_iter().map(str::to_string).collect::<Vec<_>>());
        assert_eq!(collection_errors(&RunLog::text(&output)), expected, "{case}");
    }
}
