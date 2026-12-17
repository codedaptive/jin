pub(crate) fn node_selection(nodes: &[String]) -> (String, String) {
    let first = nodes[0].as_str();
    let file = first.split_once("::").map_or(first, |(path, _)| path);
    let mut text = String::new();
    for node in nodes {
        text.push_str(node);
        text.push('\n');
    }
    (file.to_owned(), text)
}

#[cfg(test)]
#[path = "node_selection_tests.rs"]
mod tests;
