use cjin_cases::TestCase;
use cjin_report::LateFault;
use cjin_runner::StopKind;

#[derive(Default)]
pub(crate) struct ListingCut {
    pub end: Option<(StopKind, String)>,
    pub later_end: Option<(StopKind, String)>,
    pub visited: Vec<String>,
    pub fatal_source: Option<String>,
    pub picked_source: Option<String>,
    pub stops: Vec<String>,
    pub late: Vec<LateFault>,
    pub causes: Vec<String>,
    pub unclassified: Vec<TestCase>,
}
