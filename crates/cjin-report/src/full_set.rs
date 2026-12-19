pub fn full_set(reason: &str, store: bool) -> String {
    let source = if store { "store" } else { "Ting" };
    format!("full set, {source} not used: {reason}")
}
