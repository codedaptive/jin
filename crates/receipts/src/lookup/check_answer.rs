use super::Answer;

/// What `answer_on_platform` says of a check on one key: the receipt that answers a run, if one does, and the named
/// platforms still owed a proof.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckAnswer {
    /// The receipt that answers, if one does. A check naming no platforms: a counted platform's undisputed newest
    /// `failed`, else, with no dispute, a `flaky` one, else a `proven` one. A check naming platforms: the asking
    /// platform's own newest attempt when it is `proven`, `failed` or `flaky` and that platform does not dispute.
    pub answer: Option<Answer>,
    /// The named platforms, in the order named and each once, whose newest attempt is absent or does not answer;
    /// empty when the check names none.
    pub owed: Vec<String>,
}
