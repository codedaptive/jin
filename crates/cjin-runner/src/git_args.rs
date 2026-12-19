pub(crate) fn git_args(args: &[&str]) -> String {
    let mut text = String::new();
    for (index, arg) in args.iter().enumerate() {
        if index != 0 {
            text.push(' ');
        }
        let mut parts = arg.split("://");
        text.push_str(parts.next().unwrap_or_default());
        for part in parts {
            text.push_str("://");
            if let Some((_, host)) = part.rsplit_once('@') {
                text.push_str("***@");
                text.push_str(host);
            } else {
                text.push_str(part);
            }
        }
    }
    text
}

#[cfg(test)]
#[path = "git_args_tests.rs"]
mod tests;
