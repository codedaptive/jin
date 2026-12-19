use crate::Survey;

pub(crate) fn is_test(survey: &Survey, file: &str) -> bool {
    survey.tests.contains(file) || survey.zone_tests.contains_key(file)
}
