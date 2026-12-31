use crate::cases::{FileKind, Listed};
use crate::scope::Scope;

impl Listed {
    pub(crate) fn undeclared_file(&self, scope: &Scope) -> Option<&str> {
        match self.kind {
            FileKind::Undeclared | FileKind::Untold => Some(&self.file),
            FileKind::Target => self.holder.as_deref().filter(|holder| scope.undeclared.contains(*holder)),
            _ => None,
        }
    }
}
