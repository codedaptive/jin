use crate::listing::LISTING;
use crate::path_of::path_of;
use cjin_cases::FileRoles;
use cjin_rows::{never_equal, NO_READS, UNCHECKED};
use cjin_store::Store;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeptListing {
    pub source: String,
    pub code: String,
    pub why: String,
    pub roles: Option<FileRoles>,
    pub free: Option<String>,
    pub key: Option<String>,
}

impl KeptListing {
    fn unusable(self) -> KeptListing {
        KeptListing { code: UNCHECKED.into(), roles: None, free: None, key: None, ..self }
    }
}

fn parse(message: &str) -> Option<KeptListing> {
    let mut fields = message.splitn(6, '\t');
    let source = fields.next()?;
    path_of(source)?;
    let code = fields.next().unwrap_or_default();
    let why = fields.next();
    let roles_field = fields.next().filter(|field| !field.is_empty());
    let note = KeptListing {
        source: source.into(), code: code.into(), why: why.unwrap_or_default().into(),
        roles: roles_field.and_then(FileRoles::from_note_field),
        free: fields.next().filter(|hash| !hash.is_empty() && !never_equal(hash)).map(str::to_owned),
        key: fields.next().filter(|key| !key.is_empty()).map(str::to_owned),
    };
    let malformed = code.is_empty() || why.is_none() || roles_field.is_some() && note.roles.is_none();
    let incomplete = note.roles.is_some() && note.free.is_none();
    Some(if malformed || code != NO_READS && (never_equal(code) || incomplete) { note.unusable() } else { note })
}

pub(crate) fn kept_listings(store: &dyn Store) -> Result<Vec<KeptListing>, String> {
    let rows = store.findings().map_err(|error| format!("4:{error}"))?;
    let mut notes = Vec::new();
    for (_, message) in rows.into_iter().filter(|(kind, _)| kind == LISTING) {
        let Some(mut note) = parse(&message) else { continue };
        if let Some(key) = note.key.as_ref().filter(|_| note.why.is_empty()) {
            let inventories = store.inventories_of(&note.source).map_err(|error| format!("4:{error}"))?;
            if !inventories.iter().any(|inv| inv.key == *key && inv.failure.is_none()) {
                note = note.unusable();
            }
        }
        notes.push(note);
    }
    Ok(notes)
}
