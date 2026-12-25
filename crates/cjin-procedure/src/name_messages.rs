pub(crate) fn name_messages(messages: Vec<String>, roots: &[String], findings: &mut Vec<String>) {
    for message in messages {
        if !roots.iter().any(|root| message.strip_prefix(root.as_str()).is_some_and(|rest| rest.starts_with(": ")))
            && !findings.contains(&message)
        {
            findings.push(message);
        }
    }
}
