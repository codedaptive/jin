#[derive(Clone, Copy)]
pub struct UnsettledBuildWrites<'a> {
    pub unit: &'a str,
    pub files: &'a [String],
}
