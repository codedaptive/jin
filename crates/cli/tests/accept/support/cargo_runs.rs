use super::{marks, World};

/// How many `cargo test` calls the cargo shim has logged in this world: the test runs the programs it ran started.
pub fn cargo_runs(w: &World) -> usize {
    marks(w).lines().filter(|line| line.starts_with("cargo test")).count()
}
