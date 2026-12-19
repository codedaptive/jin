#[derive(Debug, PartialEq, Eq)]
pub enum RootManifest {
    Present,
    LeftOut(String),
    Missing(String),
}
