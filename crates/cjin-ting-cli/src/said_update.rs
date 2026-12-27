pub(crate) fn said_update(said: &mut Option<String>, said_now: Option<Vec<String>>) {
    if let Some(parts) = said_now {
        *said = (!parts.is_empty()).then(|| parts.join(", "));
    }
}
