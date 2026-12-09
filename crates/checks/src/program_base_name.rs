//! The program a run's word names.

/// The program a run word names: the part after its last `/` or `\`, with a trailing `.exe`, `.cmd` or `.bat` in any
/// ASCII case dropped when a stem is left (`C:\x\uv.exe` is `uv`, `.venv/bin/pytest` is `pytest`, `.exe` stays
/// `.exe`). Check files are written on any OS, and a Windows run names programs with `\` and an executable
/// extension; both separators are read on every host on purpose, so a run reads the same wherever it runs. The
/// stem's case is kept: `UV.EXE` is `UV`, which does not match the launcher name `uv`.
pub fn program_base_name(word: &str) -> &str {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    [".exe", ".cmd", ".bat"]
        .iter()
        .find_map(|ext| {
            let stem = base.len().checked_sub(ext.len()).filter(|&at| at > 0)?;
            let tail = base.get(stem..)?;
            tail.eq_ignore_ascii_case(ext).then(|| &base[..stem])
        })
        .unwrap_or(base)
}

#[cfg(test)]
#[path = "program_base_name_tests.rs"]
mod program_base_name_tests;
