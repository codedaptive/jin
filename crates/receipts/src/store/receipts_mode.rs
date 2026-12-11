#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ReceiptsMode {
    #[default]
    Shared,
    Local { ccjin: String },
    NotSettled,
}
