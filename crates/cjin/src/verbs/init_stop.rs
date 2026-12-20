pub(super) fn init_stop(refused: &cjin_discovery::Refused) -> Option<String> {
    let (_, stop) = refused.stopped.as_ref()?;
    Some(refused.fatal.as_ref().filter(|fatal| fatal.starts_with("1:")).unwrap_or(stop).clone())
}
