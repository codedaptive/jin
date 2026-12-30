use cjin_rows::NO_READS;

pub(crate) fn listing_note(
    source: &str, code: &str, why: &str, key: Option<&str>, roles: Option<(String, String)>,
) -> (Vec<String>, String) {
    let mut message = format!("{source}\t{code}\t{why}");
    let mut identity = vec![source.to_owned()];
    if why.is_empty() {
        match roles {
            Some((roles, free)) => message.push_str(&format!("\t{roles}\t{free}")),
            None if key.is_some() => message.push_str("\t\t"),
            None => {}
        }
        if code == NO_READS {
            identity.extend([code.into(), "clean".into()]);
        }
    } else if let Some(key) = key {
        identity.extend(["failed".into(), key.into()]);
        message.push_str("\t\t");
    } else {
        identity.push(code.into());
    }
    if let Some(key) = key {
        message.push_str(&format!("\t{key}"));
    }
    (identity, message)
}
