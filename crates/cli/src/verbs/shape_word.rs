//! shape_word: how `ccjin init` names a shape it proposed checks from.

/// The words `ccjin init` prints for `shape`, in its text and its JSON `shapes`.
pub(crate) fn shape_word(shape: checks::Shape) -> &'static str {
    match shape {
        checks::Shape::CargoWorkspace => "cargo workspace",
        checks::Shape::Pytest => "pytest",
    }
}
