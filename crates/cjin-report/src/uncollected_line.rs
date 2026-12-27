pub fn uncollected_line(root: &str, tool: &str, path: &str, output: &str) -> String {
    format!("Listing {root}: {tool} could not collect {path}:\n{output}")
}
