pub fn store_stands(index: &checks::CheckIndex<'_>) -> bool {
    index.receipts() == checks::Receipts::Local
}
