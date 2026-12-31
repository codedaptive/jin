#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Held {
    pub results: Vec<String>,
    pub receipts: Vec<String>,
    pub listings: Vec<(String, String)>,
}
