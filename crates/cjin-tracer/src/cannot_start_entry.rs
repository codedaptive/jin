pub fn cannot_start_entry(program: &str, reason: &str) -> String {
    format!("{program} ({reason}) (TracerCannotStart)")
}
