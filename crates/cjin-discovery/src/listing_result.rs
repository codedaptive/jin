use crate::Refused;
use cjin_cases::TestCase;

pub(crate) type ListingResult = Result<(Vec<TestCase>, Vec<String>, Option<String>, Refused), String>;
