//! command_words: a check definition's command, as `ccjin show` prints it in text and JSON and as the seam reads an
//! ad hoc check's words from its receipt (`seam::adhoc_words`).

/// The command's words: the definition's `run` member when it is an array of strings, else `None`.
pub(crate) fn command_words(definition: &serde_json::Value) -> Option<Vec<String>> {
    definition.get("run")?.as_array()?.iter().map(|word| word.as_str().map(str::to_owned)).collect()
}
