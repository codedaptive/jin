pub(crate) fn untold_test(test: &str, file: &str, levels: &[String]) -> String {
    let why = if levels.is_empty() { "none of them declares a level".to_string() } else { format!("they declare different levels ({})", levels.join(", ")) };
    format!(
        "{test} is left out: Ting could not place it in a file, so it belongs to its test target {file} as a whole, and the \
         target's test files cannot give it a level: {why}. Its node's receipt stands only for the tests it holds (partial)."
    )
}
