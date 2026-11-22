use super::python_starts::python_starts;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn finds_what_python_starts() {
    let rows: Vec<(&str, &str, usize, Option<usize>)> = vec![
        ("module", "python -m pytest -q", 0, Some(2)),
        ("module after flags", "python3 -B -u -m pytest", 0, Some(4)),
        ("grouped flags", "python3.12 -OO -Bu -m pytest", 0, Some(4)),
        ("warning value, next word", "python -W error -m pytest", 0, Some(4)),
        ("option value, attached", "python -Xdev -Werror -m pytest", 0, Some(4)),
        ("hash-based pycs value", "python --check-hash-based-pycs never -m pytest", 0, Some(4)),
        ("script, not the word after it", "python script.py pytest", 0, Some(1)),
        ("script after a flag", "python -u tools/run.py", 0, Some(2)),
        ("python not first", "env python -m pytest", 1, Some(3)),
        ("command string", "python -c import_pytest", 0, None),
        ("command string grouped", "python -Bc import_pytest", 0, None),
        ("stdin", "python - pytest", 0, None),
        ("module attached", "python -mpytest", 0, None),
        ("module missing", "python -m", 0, None),
        ("unknown option", "python -Z -m pytest", 0, None),
        ("help long option", "python --help", 0, None),
        ("nothing to start", "python -u", 0, None),
    ];
    for (case, run, at, expected) in rows {
        assert_eq!(python_starts(&words(run), at), expected, "{case}");
    }
}
