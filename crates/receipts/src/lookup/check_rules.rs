/// What the check itself asks of its receipts (spec s4): a proof from each named platform, or, with none named,
/// one from any platform unless another platform's newest receipt failed; whether it is `fresh`, never answered
/// by an old run; and whether a `flaky` verdict counts as proven for it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CheckRules {
    /// The platforms that must each have a proof of their own, and the only ones that count; empty: every platform
    /// counts, and one proof from any platform is enough unless another platform's newest receipt failed.
    pub platforms: Vec<String>,
    /// The check's receipt is a record with an age, counted only when the caller allows its age (spec s12).
    pub fresh: bool,
    /// The check's `flaky_ok`: a `flaky` verdict counts as proven for this check (spec s4, s9).
    pub flaky_ok: bool,
}
