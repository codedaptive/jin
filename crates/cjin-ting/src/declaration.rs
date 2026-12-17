/// Where a function or method is declared: its file (repository-relative, forward slashes) and its qualified name
/// (`Owner::name` for a method, an extension's included; `name` for a free function).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Declaration {
    pub path: String,
    pub qualified: String,
}
