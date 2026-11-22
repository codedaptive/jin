use super::is_go_launcher::is_go_launcher;
use crate::run::tool_at;

/// go's flags that make `go test` print a line for every test, each also taking a value after `=`.
const REPORT_FLAGS: &[&str] = &["v", "test.v", "json"];

/// The check's `run` words with `-v` right after the first word that is exactly `test` after the go word, so a plainly
/// written `go test` names every test it ran, not only the failed ones. The go word is the program (the first word)
/// when its base name is `go` (`go`, `/usr/local/go/bin/go`), or the word `env` starts when that is go
/// (`env GOFLAGS=x go test ./...`, not `env make go test`); the rule is `tool_at`'s with `is_go_launcher`. Any other
/// program is left as written: `make test` given `-v` would be `make test -v`, and make reads `-v` as `--version`,
/// prints it and runs no test. Unchanged too when no word after the go word is `test`, or when a word before `-args`
/// already asks for per-test lines: `-v`, `-test.v` or `-json`, alone or with `=<value>`, after one dash or two (go
/// accepts both).
/// Words after `-args` go to the test binary, so they are not looked at.
pub(crate) fn report_command(run: &[String]) -> Vec<String> {
    let args_at = run.iter().position(|word| word == "-args").unwrap_or(run.len());
    let test_at = tool_at(run, "go", is_go_launcher)
        .and_then(|go_at| run.iter().skip(go_at + 1).position(|word| word == "test").map(|at| at + go_at + 1));
    match test_at {
        Some(at) if !run[..args_at].iter().any(|word| asks_per_test(word)) => {
            let mut words = run.to_vec();
            words.insert(at + 1, "-v".to_string());
            words
        }
        _ => run.to_vec(),
    }
}

/// Whether the word is one of `REPORT_FLAGS` after one or two dashes, alone or with `=<value>`.
fn asks_per_test(word: &str) -> bool {
    let Some(flag) = word.strip_prefix('-') else {
        return false;
    };
    let flag = flag.strip_prefix('-').unwrap_or(flag);
    let name = flag.split_once('=').map_or(flag, |(name, _)| name);
    REPORT_FLAGS.contains(&name)
}
