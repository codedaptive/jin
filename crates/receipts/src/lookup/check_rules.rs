/// What the check itself asks of its receipts (spec s4): a proof from each named platform, or, with none named,
/// one from any platform; and whether it is `fresh`, never answered by an old run.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CheckRules {
    /// The platforms that must each have a proof of their own; empty: one proof from any platform is enough.
    pub platforms: Vec<String>,
    /// The check's receipt is a record with an age, counted only when the caller allows its age (spec s12).
    pub fresh: bool,
}
