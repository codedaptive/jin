pub(crate) fn unknown_level(file: &str, word: &str, levels: &[String]) -> String {
    let listed = levels.join(", ");
    format!("{file} declares level {word}, which jin.toml does not list (levels: {listed}), so it is read as no declaration \
        and runs at every level its place allows. Declare one of: {listed}.")
}
