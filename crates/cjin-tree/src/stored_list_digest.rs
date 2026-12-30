use crate::names_hash;

pub fn stored_list_digest<'a>(key: &str, git: bool, names: Option<impl Iterator<Item = &'a str>>) -> String {
    let Some(names) = names else { return cjin_rows::ABSENT.to_owned() };
    let mut kept = names.peekable();
    if git && key != "." && kept.peek().is_none() {
        return cjin_rows::ABSENT.to_owned();
    }
    names_hash(kept.map(|name| (name, None)))
}

#[cfg(test)]
#[path = "stored_list_digest_tests.rs"]
mod stored_list_digest_tests;
