pub(crate) fn name_messages(messages: Vec<String>, skip: &[String], findings: &mut Vec<String>) {
    for message in messages {
        if !skip.iter().any(|root| message.starts_with(root.as_str())) && !findings.contains(&message) {
            findings.push(message);
        }
    }
}
