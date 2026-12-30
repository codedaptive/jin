#[derive(Debug)]
pub enum PlaceRead {
    Absent,
    Unreadable { kind: std::io::ErrorKind, error: String },
    Undecodable { error: String },
    Table(toml::Table),
    Text(String),
}
