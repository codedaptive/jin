use crate::listing::LISTING;
use cjin_store::Store;

pub(crate) fn kept_listings(store: &dyn Store) -> Result<Vec<(String, String, String)>, String> {
    let rows = store.findings().map_err(|e| format!("4:{e}"))?;
    Ok(rows.into_iter().filter(|(kind, _)| kind == LISTING).filter_map(|(_, message)| {
        let mut parts = message.splitn(3, '\t');
        let (source, code, why) = (parts.next()?, parts.next()?, parts.next()?);
        crate::path_of::path_of(source)?;
        (!cjin_rows::never_equal(code)).then(|| (source.to_owned(), code.to_owned(), why.to_owned()))
    }).collect())
}
