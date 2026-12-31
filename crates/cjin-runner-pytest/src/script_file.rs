use std::io::Write;
use std::path::Path;

pub(crate) fn script_file(path: &Path, script: &str) -> std::io::Result<()> {
    let mut file = std::fs::File::create_new(path)?;
    write!(file, "import sys\nif not getattr(sys.flags, \"safe_path\", False):\n    sys.path[0] = \"\"\n{script}").inspect_err(|_| {
        drop(file);
        let _ = std::fs::remove_file(path);
    })
}
