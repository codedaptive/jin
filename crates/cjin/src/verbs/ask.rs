pub(super) struct Ask<'a> {
    pub(super) json: bool,
    pub(super) level: Option<&'a str>,
    pub(super) keep: &'a dyn Fn(&[String]) -> bool,
}
