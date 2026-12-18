use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ZoneTable {
    pub(crate) name: String,
    pub(crate) paths: Vec<String>,
    #[serde(default)]
    pub(crate) shared: bool,
}
