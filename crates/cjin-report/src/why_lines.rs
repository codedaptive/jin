pub(crate) fn why_lines(ran: &crate::Ran) -> Vec<String> {
    crate::run_why::run_why(&ran.why_error).into_iter().chain(cjin_cases::shown_reasons(&ran.why)).collect()
}
