use std::path::Path;

use super::powershell::powershell;
use super::ps_quote::ps_quote;
use super::saved::Saved;

pub(crate) fn put_back(path: &Path, saved: &Saved) -> Result<(), String> {
    let script = format!(
        "$i = Get-Item -LiteralPath {path} -Force; \
         if ($i.PSIsContainer) {{ $s = New-Object System.Security.AccessControl.DirectorySecurity }} \
         else {{ $s = New-Object System.Security.AccessControl.FileSecurity }}; \
         $s.SetSecurityDescriptorSddlForm('{dacl}', 'Access'); \
         $i.SetAccessControl($s)",
        path = ps_quote(path)?,
        dacl = saved.dacl
    );
    powershell(&script).map(drop).map_err(|e| format!("{e}; the saved DACL is {}", saved.dacl))
}
