//! shape_word: how `tn init` names a shape it proposed checks from.

/// The words `tn init` prints for `shape`, in its text and its JSON `shapes`.
pub(crate) fn shape_word(shape: checks::Shape) -> &'static str {
    match shape {
        checks::Shape::CargoWorkspace => "cargo workspace",
        checks::Shape::Pytest => "pytest",
    }
}
