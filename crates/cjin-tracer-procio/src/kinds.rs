use procio::ReadKind;

pub(crate) fn kinds(paths: std::collections::BTreeMap<std::path::PathBuf, ReadKind>)
    -> std::collections::BTreeMap<std::path::PathBuf, &'static str> {
    paths.into_iter().map(|(path, kind)| (path, match kind {
        ReadKind::Probe => cjin_rows::STAT,
        ReadKind::List => cjin_rows::LIST,
        ReadKind::Open | ReadKind::Write | ReadKind::Create => cjin_rows::WT,
    })).collect()
}
