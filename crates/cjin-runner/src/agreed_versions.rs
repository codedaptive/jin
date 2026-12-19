pub fn agreed_versions(
    answers: impl IntoIterator<Item = Option<Vec<(String, String)>>>,
) -> Option<Vec<(String, String)>> {
    let mut answers = answers.into_iter();
    let first = answers.next()??;
    answers.all(|answer| answer.as_ref() == Some(&first)).then_some(first)
}
