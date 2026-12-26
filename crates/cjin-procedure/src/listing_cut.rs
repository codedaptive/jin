use cjin_cases::TestCase;
use cjin_report::LateFault;

#[derive(Default)]
pub(crate) struct ListingCut {
    pub end: Option<String>,
    pub later_end: Option<String>,
    pub stops: Vec<String>,
    pub late: Vec<LateFault>,
    pub causes: Vec<String>,
    pub unclassified: Vec<TestCase>,
}
