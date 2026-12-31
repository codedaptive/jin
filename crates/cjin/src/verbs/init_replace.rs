use cjin_runner::{RunFault, StopKind};

pub(crate) fn init_replace(path: &std::path::Path, text: &str, stopped: &dyn Fn() -> bool) -> Result<(), RunFault> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let beside = path.with_file_name(format!(".{name}.cjin-init-{}", std::process::id()));
    let error = |e: std::io::Error| RunFault::from(format!("4:{}: {e}", path.display()));
    std::fs::write(&beside, text).map_err(error)?;
    if stopped() {
        let _ = std::fs::remove_file(&beside);
        return Err(RunFault::Stopped(
            StopKind::Ended,
            format!("{} was not written, because Jin was told to stop; the same command writes it.", path.display()),
        ));
    }
    std::fs::rename(&beside, path).map_err(|e| {
        let _ = std::fs::remove_file(&beside);
        error(e)
    })
}
