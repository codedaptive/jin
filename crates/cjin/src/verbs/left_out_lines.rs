use std::collections::BTreeSet;

pub(crate) fn left_out_lines(roots: &[String], left_out: &BTreeSet<String>) -> Vec<String> {
    let mut lines = Vec::new();
    for root in roots {
        lines.push(format!("{root} was not listed: this folder leaves it out; run init in a checkout that holds it to list it"));
    }
    for path in left_out {
        if matches!(path.rsplit('/').next(), Some("Cargo.toml" | "Package.swift")) {
            lines.push(format!("{path} is left out by this folder, so init cannot tell whether a zone belongs to it; run init in a checkout that holds it"));
        }
    }
    lines
}
