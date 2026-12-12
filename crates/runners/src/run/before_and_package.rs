use std::borrow::Cow;
use std::path::Path;

use checks::Check;

use crate::cover::{command_cover, command_input_words, covered_hash_over, package_paths, path_is_dir};
use crate::cover::{read_covered_code, CoveredCode, EntriesReader};

type RunCover<'a> = (Cow<'a, CoveredCode>, Cow<'a, [String]>, Check);

pub(crate) fn before_and_package<'a>(
    check: &Check,
    repo_root: &Path,
    before: Option<&'a CoveredCode>,
    package: Option<&'a [String]>,
) -> Result<RunCover<'a>, String> {
    let before = before.map_or_else(
        || read_covered_code(check, repo_root).map(Cow::Owned),
        |before| Ok(Cow::Borrowed(before)),
    )?;
    let package = match package {
        Some(package) => Cow::Borrowed(package),
        None => Cow::Owned(package_paths(&EntriesReader::at(repo_root, &before.entries), check)?),
    };
    let cover = command_cover(check, &command_input_words(check, repo_root, &before.entries, &path_is_dir));
    if cover.also == check.also {
        return Ok((before, package, cover));
    }
    let hash = covered_hash_over(&before.entries, &cover, &package);
    if hash == before.hash {
        return Ok((before, package, cover));
    }
    Ok((Cow::Owned(CoveredCode { entries: before.entries.clone(), hash }), package, cover))
}
