pub(crate) fn left_out_roots<'a>(
    omitted: impl IntoIterator<Item = (&'a str, String)>, id: &str, level: &str, findings: &mut Vec<String>,
) -> bool {
    let mut any = false;
    for (runner, target) in omitted {
        any = true;
        let prefix = format!("{} was not listed:", cjin_cases::source_key(runner, &target));
        if !findings.iter().any(|line| line.starts_with(&prefix)) {
            findings.push(format!("{prefix} this folder leaves it out, so {id} {level} gets no receipt here; \
                prove in a folder that holds it."));
        }
    }
    any
}
