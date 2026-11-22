/// A number claimed elsewhere, as `--claim` gives it: the name and value a measure printed, and its unit if given.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimArg {
    pub name: String,
    pub value: f64,
    pub unit: Option<String>,
}
