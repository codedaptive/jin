#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncollectedBuild {
    Alone,
    BuiltFrom,
    NotBuiltFrom,
    CannotTell,
}
