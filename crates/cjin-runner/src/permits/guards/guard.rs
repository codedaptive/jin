pub trait Guard: Sync {
    fn passed(&self) -> bool;
}
