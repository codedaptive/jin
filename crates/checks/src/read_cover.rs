//! Reads what a check covers from its `covers` and `package` fields.

use toml::de::DeTable;

use crate::as_paths::as_paths;
use crate::as_string::as_string;
use crate::read_field::read_field;
use crate::value_error::ValueError;
use crate::Cover;

/// The check's cover: `Repository` when `covers` is absent, `Package` for `covers = "package"` (with `package` when
/// given), else the listed paths and globs resolved from the file's folder `dir`; `"."` is that folder itself (`.` at
/// the root).
/// An empty list is a problem: it would cover nothing, so its receipts would answer for any code. Problems go onto
/// `errors`; the cover returned with a problem is a stand-in, since a check with a problem is dropped.
pub(crate) fn read_cover(table: &DeTable<'_>, dir: &str, errors: &mut Vec<ValueError>) -> Cover {
    let package = read_field(table, "package", errors, as_string);
    let covers = table.get("covers");
    let by_package = covers.and_then(|c| c.get_ref().as_str()) == Some("package");
    if let (Some(written), false) = (table.get("package"), by_package) {
        errors.push(ValueError {
            at: written.span().start,
            what: "package needs covers = \"package\"".to_string(),
            fix: "set covers = \"package\", or remove package".to_string(),
        });
    }
    match covers {
        None => Cover::Repository,
        Some(_) if by_package => Cover::Package(package),
        Some(c) if c.get_ref().is_str() => {
            errors.push(ValueError {
                at: c.span().start,
                what: "`covers` is not a list of paths or \"package\"".to_string(),
                fix: "write covers = [\"path/\"] or covers = \"package\"".to_string(),
            });
            Cover::Repository
        }
        Some(c) if c.get_ref().as_array().is_some_and(|items| items.is_empty()) => {
            errors.push(ValueError {
                at: c.span().start,
                what: "`covers` is an empty list, so it covers nothing".to_string(),
                fix: "name the paths it covers, or leave covers out for the whole repository".to_string(),
            });
            Cover::Repository
        }
        Some(_) => read_field(table, "covers", errors, |v, f| as_paths(v, f, dir, false, true, true))
            .map_or(Cover::Repository, Cover::Paths),
    }
}

#[cfg(test)]
#[path = "read_cover_tests.rs"]
mod read_cover_tests;
