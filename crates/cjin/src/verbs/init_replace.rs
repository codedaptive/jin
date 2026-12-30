use cjin_runner::{RunFault, StopKind};
use std::io::Write;

pub(crate) fn init_replace(
    path: &std::path::Path, text: &str, create_only: bool, original_edit: Option<&str>, stopped: &dyn Fn() -> bool,
) -> Result<(), RunFault> {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let beside = path.with_file_name(format!(".{name}.cjin-init-{}", std::process::id()));
    let error = |e: std::io::Error| RunFault::from(format!("4:{}: {e}", path.display()));
    if create_only {
        let mut staged = std::fs::OpenOptions::new().write(true).create_new(true).open(&beside)
            .map_err(error)?;
        let written = staged.write_all(text.as_bytes());
        drop(staged);
        written.map_err(|e| {
            let _ = std::fs::remove_file(&beside);
            error(e)
        })?;
    } else {
        std::fs::write(&beside, text).map_err(error)?;
    }
    let published = if stopped() {
        Err(RunFault::Stopped(
            StopKind::Ended,
            format!("{} was not written, because Jin was told to stop; the same command writes it.", path.display()),
        ))
    } else if create_only {
        std::fs::hard_link(&beside, path).map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => RunFault::from(format!(
                "4:{}: it appeared or already exists, though cjin init read that it was not there, so it was not \
                 written over; look at what is there, then run cjin init again.", path.display()
            )),
            _ => error(e),
        })
    } else {
        require_unchanged(path, original_edit).and_then(|()| std::fs::rename(&beside, path).map_err(error))
    };
    if create_only || published.is_err() {
        let _ = std::fs::remove_file(&beside);
    }
    published
}

fn require_unchanged(path: &std::path::Path, original_edit: Option<&str>) -> Result<(), RunFault> {
    let Some(original) = original_edit else { return Ok(()) };
    if crate::context::config_text(path)?.as_deref() == Some(original) {
        return Ok(());
    }
    Err(RunFault::from(format!(
        "4:{}: it changed or was removed after cjin init read it, so it was not written over; look at what is there, \
         then run cjin init again.", path.display()
    )))
}
