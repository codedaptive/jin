use cjin_runner::Uncollected;

pub(crate) struct Collected {
    pub nodes: Vec<String>,
    pub uncollected: Vec<Uncollected>,
}
