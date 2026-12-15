/// The result that holds for one test.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct HeldTest {
    pub test: String,
    pub result: String,
    pub outcome: String,
}
