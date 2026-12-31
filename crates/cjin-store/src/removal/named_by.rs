#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamedBy<N> {
    Root,
    Groups(Vec<N>),
}
