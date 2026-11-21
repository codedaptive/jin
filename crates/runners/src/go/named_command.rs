use super::run_pattern::run_pattern;

/// go's flags that choose which tests run, each given its value as the next word or after `=`.
const RUN_FLAGS: &[&str] = &["-run", "--run", "-test.run"];

/// The check's `run` words narrowed to the tests `names` names, or None when they cannot be: `run_pattern` has no
/// pattern for them, or no word of `run` is exactly `test`. Before a `-args` word, any `-run`, `--run` or
/// `-test.run` word with the value word after it, and any `-run=...`, `--run=...` or `-test.run=...` word, is
/// removed, since the named set replaces it; `-run=<pattern>` goes right after the first `test` word. Words after
/// `-args` go to the test binary and are left as they are.
pub(crate) fn named_command(run: &[String], names: &[String]) -> Option<Vec<String>> {
    let pattern = run_pattern(names)?;
    let test_at = run.iter().position(|word| word == "test")?;
    let args_at = run.iter().position(|word| word == "-args").unwrap_or(run.len());
    let mut words = Vec::with_capacity(run.len() + 1);
    let mut skip_value = false;
    for (index, word) in run.iter().enumerate() {
        if skip_value {
            skip_value = false;
            continue;
        }
        if let Some(takes_value) = run_flag(word).filter(|_| index < args_at) {
            skip_value = takes_value;
            continue;
        }
        words.push(word.clone());
        if index == test_at {
            words.push(format!("-run={pattern}"));
        }
    }
    Some(words)
}

/// For a run flag: Some(true) when its value is the next word, Some(false) when it is after `=`; else None.
fn run_flag(word: &str) -> Option<bool> {
    if RUN_FLAGS.contains(&word) {
        return Some(true);
    }
    let with_value = RUN_FLAGS.iter().any(|flag| word.strip_prefix(flag).is_some_and(|rest| rest.starts_with('=')));
    with_value.then_some(false)
}
