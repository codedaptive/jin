pub(crate) fn nodes(output: &str) -> Vec<String> {
    output.lines().filter_map(|line| line.strip_prefix("CJIN_NODE ").map(String::from)).collect()
}
