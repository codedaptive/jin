use std::ffi::OsString;

use procio::Cmd;

use super::run_words;

#[test]
fn gives_the_program_then_its_arguments_as_text() {
    #[cfg(unix)]
    let non_utf8 = {
        use std::os::unix::ffi::OsStringExt;
        Some(OsString::from_vec(vec![b'a', 0xff, b'b']))
    };
    #[cfg(not(unix))]
    let non_utf8: Option<OsString> = None;
    let mut rows: Vec<(&str, OsString, Vec<OsString>, Vec<&str>)> = vec![
        ("program alone", "pytest".into(), vec![], vec!["pytest"]),
        ("program with args", "npx".into(), vec!["vitest".into(), "run".into()], vec!["npx", "vitest", "run"]),
    ];
    if let Some(word) = non_utf8 {
        rows.push(("non-UTF-8 word", "pytest".into(), vec![word], vec!["pytest", "a\u{FFFD}b"]));
    }
    let mut failures = Vec::new();
    for (name, program, args, expected) in rows {
        let words = run_words(&Cmd { args, ..Cmd::new(program) });
        if words != expected {
            failures.push(format!("{name}: {words:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
