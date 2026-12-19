pub(crate) enum PackageError {
    Missing(String),
    LeftOut { root: String, path: String },
    Failed(String),
}
