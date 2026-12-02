//! One kind of repository this build can propose checks for.

/// One kind of repository this build can propose checks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A `Cargo.toml` at the top of the repository: one package or a workspace.
    CargoWorkspace,
    /// Pytest configuration at the top of the repository.
    Pytest,
}
