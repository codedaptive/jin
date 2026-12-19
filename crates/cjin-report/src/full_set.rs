pub fn full_set(reason: &str, store: bool, ting: Option<&str>) -> String {
    if let (true, Some(t)) = (store, ting) {
        return format!("full set, Ting not used: {t}. full set, store not used: {reason}");
    }
    let source = if store { "store" } else { "Ting" };
    format!("full set, {source} not used: {reason}")
}
