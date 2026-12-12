use super::is_python_launcher::is_python_launcher;
use crate::run::tool_at;

pub(crate) fn durations_command(run: &[String]) -> Vec<String> {
    let mut words = run.to_vec();
    let Some(index) = tool_at(run, "pytest", is_python_launcher) else {
        return words;
    };
    if !run[index + 1..].iter().any(|word| word == "--durations" || word.starts_with("--durations=")) {
        words.insert(index + 1, "--durations=0".into());
    }
    words
}
