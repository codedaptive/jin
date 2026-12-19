#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileKind {
    Declared,
    Product,
    Undeclared,
    Target,
    Untold,
}
