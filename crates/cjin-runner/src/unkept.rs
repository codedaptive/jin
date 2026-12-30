mod message;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unkept {
    Changed(String),
    LateReports,
    Lost,
}
