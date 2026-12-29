use std::path::Path;

pub(super) fn bookkeeping(outputs: &super::artifacts::Artifacts, trace: &cjin_execution::TraceInputs, target: &Path, path: &Path, file: &Path) -> bool {
    let debug = target.join("debug");
    let locks = [".cargo-lock", ".cargo-artifact-lock", ".cargo-build-lock"];
    let unit_state = file.strip_prefix(debug.join("build")).ok()
        .and_then(|rel| rel.iter().nth(2)).is_some_and(|name| name == "fingerprint" || name == "run");
    let stat = trace.kinds.get(path) == Some(&cjin_rows::STAT);
    let probe = stat && file.is_dir();
    let symbols = stat && file.extension().is_some_and(|s| s == "dSYM")
        && outputs.files.contains_key(&file.with_extension(""));
    let search = file.is_dir() && outputs.files.keys().any(|out| out.starts_with(file))
        && (probe || outputs.files.keys().any(|out| out.parent() == Some(file)));
    if !symbols && !search && !probe && !unit_state && file != target.join(".rustc_info.json")
        && !file.starts_with(debug.join(".fingerprint")) && !locks.iter().any(|name| file == debug.join(name)) {
        return false;
    }
    let mut found = false;
    for process in trace.processes.values().filter(|p| p.paths.contains_key(path)) {
        match process.image.file_stem().and_then(|s| s.to_str()) {
            Some("cargo") => {}
            Some("rustdoc" | "rustc") if search => {}
            _ => return false,
        }
        found = true;
    }
    found
}
