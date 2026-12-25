pub(crate) fn fault_tool(reason: &str) -> &'static str {
    match reason {
        "ting-not-ready" | "no-ting" => "ccting",
        _ => "ccjin",
    }
}
