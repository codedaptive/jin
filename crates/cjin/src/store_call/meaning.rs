use super::CallKind;

impl CallKind {
    pub(crate) fn meaning(self) -> &'static str {
        match self {
            CallKind::RunsTests => "the tests it would have answered for run fresh",
            CallKind::Init => "it cannot keep the test listings it made",
            CallKind::Show => "it cannot show the findings and results the store holds",
            CallKind::Prune => "it cannot prune the store",
            CallKind::Proven => "it cannot answer from the receipts the store holds",
            CallKind::Forget => "it cannot clear the results the store holds",
            CallKind::TestsFor => "it cannot name the tests the store records for these files",
        }
    }
}
