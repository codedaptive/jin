pub fn unreadable_name(name: &str) -> bool {
    name.contains(char::REPLACEMENT_CHARACTER) || has_unpaired_backslash(name)
}

fn has_unpaired_backslash(name: &str) -> bool {
    let mut input = name.bytes();
    while let Some(byte) = input.next() {
        if byte == b'\\' && input.next() != Some(b'\\') {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[path = "unreadable_name_tests.rs"]
mod unreadable_name_tests;
