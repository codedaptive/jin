use procio::Cmd;

/// The run's words: program first, then its arguments, each as lossy UTF-8 text, the form the readers (`tool_at`)
/// read.
pub(crate) fn run_words(base: &Cmd) -> Vec<String> {
    std::iter::once(&base.program).chain(&base.args).map(|w| w.to_string_lossy().into_owned()).collect()
}
