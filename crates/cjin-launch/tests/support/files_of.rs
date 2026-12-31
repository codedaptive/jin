pub fn files_of(cases: &[(cjin_cases::TestCase, Vec<String>)]) -> std::collections::BTreeMap<String, String> {
    cases.iter().map(|(case, _)| (case.id.clone(), case.file())).collect()
}
