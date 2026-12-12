pub(crate) fn failures_list_name(line: &str, in_list: &mut bool) -> Option<String> {
    let name = line.trim();
    if name == "failures:" {
        *in_list = true;
        return None;
    }
    if !*in_list {
        return None;
    }
    *in_list = line.starts_with(char::is_whitespace) && name.split_whitespace().count() == 1;
    in_list.then(|| name.to_owned())
}
