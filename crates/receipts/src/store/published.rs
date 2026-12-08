/// What a publish did: whether the receipt went into the shared directory, and the ids of the receipts it
/// removed there (the same check's receipts for the same platform of another key, and older unsigned or mismatched
/// ones when it is validly signed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Published {
    pub shared: bool,
    pub removed: Vec<String>,
}
