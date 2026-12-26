use std::path::Path;

use super::powershell::powershell;
use super::ps_quote::ps_quote;
use super::saved::Saved;

pub(crate) fn save(path: &Path) -> Result<Saved, String> {
    let script = format!(
        "(Get-Item -LiteralPath {} -Force).GetAccessControl('Access').GetSecurityDescriptorSddlForm('Access')",
        ps_quote(path)?
    );
    let dacl = powershell(&script)?.trim().to_string();
    if !dacl.starts_with("D:") {
        return Err(format!("no DACL read for {}: {dacl}", path.display()));
    }
    Ok(Saved { dacl })
}
