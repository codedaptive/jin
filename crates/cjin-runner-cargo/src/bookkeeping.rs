use std::path::Path;

pub(super) fn bookkeeping(
    outputs: &super::artifacts::Artifacts, trace: &cjin_execution::TraceInputs,
    canonical_target: &Path, trace_name: &Path, canonical_reached: &Path,
) -> bool {
    let debug = canonical_target.join("debug");
    let locks = [".cargo-lock", ".cargo-artifact-lock", ".cargo-build-lock"];
    let unit_state = canonical_reached.strip_prefix(debug.join("build")).ok()
        .and_then(|rel| rel.iter().nth(2)).is_some_and(|name| name == "fingerprint" || name == "run");
    let stat = trace.kinds.get(trace_name) == Some(&cjin_rows::STAT);
    let directory = canonical_reached.is_dir();
    let probe = stat && directory;
    let symbols = stat && canonical_reached.extension().is_some_and(|s| s == "dSYM")
        && outputs.files.contains_key(&canonical_reached.with_extension(""));
    let search = directory && outputs.files.keys().any(|out| out.starts_with(canonical_reached))
        && (probe || outputs.files.keys().any(|out| out.parent() == Some(canonical_reached)));
    if !symbols && !search && !probe && !unit_state && canonical_reached != canonical_target.join(".rustc_info.json")
        && !canonical_reached.starts_with(debug.join(".fingerprint")) && !locks.iter().any(|name| canonical_reached == debug.join(name)) {
        return false;
    }
    let mut found = false;
    for process in trace.processes.values().filter(|p| p.paths.contains_key(trace_name)) {
        match process.image.file_stem().and_then(|s| s.to_str()) {
            Some("cargo") => {}
            Some("rustdoc" | "rustc") if search => {}
            _ => return false,
        }
        found = true;
    }
    found
}
