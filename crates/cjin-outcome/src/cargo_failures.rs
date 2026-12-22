pub fn cargo_failures(code: Option<i32>, output: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
    let own = crate::join_glued::join_glued(crate::own_transcript::own_transcript(output), code);
    crate::own_failures::own_failures(&own, names)
}
