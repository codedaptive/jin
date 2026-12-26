pub(crate) fn name_stopped_root(gone: Option<&str>, stopped: Option<&(String, String, cjin_runner::StopKind)>, findings: &mut Vec<String>) {
    let (Some(_), Some((root, stop, _))) = (gone, stopped) else { return };
    let line = format!("{root}: {stop}");
    if !findings.contains(&line) {
        findings.push(line);
    }
}
