pub(crate) fn ceiling(questions: &[(String, Vec<String>)]) -> usize {
    questions.iter().map(|(_, among)| cjin_ting_cli::path_globs(among).len()).sum()
}
