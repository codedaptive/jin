//! run_step: the `ccjin run` step that runs one check again, declared or ad hoc (spec s4, s5).

/// The step that runs check `id` again with `options`. A declared check (`adhoc` empty) is `ccjin run`, its id as one
/// sh word, then each option. An ad hoc check is selected by no id, since a selector names only a declared check: its
/// step is `ccjin run`, each option, `--`, then its command words `adhoc`, each as one sh word. The options come before
/// `--` because `ccjin run` reads every word after `--` as the command.
pub(crate) fn run_step(id: &str, adhoc: &[String], options: &[&str]) -> String {
    let options: String = options.iter().map(|option| format!(" {option}")).collect();
    if adhoc.is_empty() {
        return format!("ccjin run {}{options}", crate::shell_quote(id));
    }
    let words: String = adhoc.iter().map(|word| format!(" {}", crate::shell_quote(word))).collect();
    format!("ccjin run{options} --{words}")
}
