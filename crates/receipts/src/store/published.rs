/// What a publish did: whether the receipt went into the shared directory, and the ids of the receipts it
/// replaced there (the same check's earlier receipts for the same platform).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Published {
    pub shared: bool,
    pub removed: Vec<String>,
}
