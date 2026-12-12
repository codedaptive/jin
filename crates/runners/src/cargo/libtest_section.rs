#[derive(Default)]
pub(crate) struct LibtestSection {
    pub(crate) summary: Option<(u64, u64)>,
    pub(crate) read: (u64, u64),
    pub(crate) listed: Vec<String>,
    pub(crate) in_list: bool,
    pub(crate) waiting: Vec<(String, (usize, usize))>,
}
