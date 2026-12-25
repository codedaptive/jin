pub(crate) fn sole_holder(tests: &[(String, Option<String>)]) -> Option<&String> {
    let holder = tests.first()?.1.as_ref()?;
    tests.iter().all(|(_, other)| other.as_ref() == Some(holder)).then_some(holder)
}
