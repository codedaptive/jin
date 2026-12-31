pub(crate) fn nothing_indexed(stderr: &str) -> Option<String> {
    let (_, rest) = stderr.split_once("nothing indexed under \"")?;
    let (folder, _) = rest.split_once('"')?;
    Some(folder.to_owned())
}
