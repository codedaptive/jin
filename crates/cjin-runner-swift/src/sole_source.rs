use crate::Target;

pub(crate) fn sole_source(declared: Option<&[String]>, target: &Target) -> Option<String> {
    let mut sources = target.files.iter().filter(|f| target.declares(f));
    let first = sources.next()?;
    if sources.next().is_none() {
        return Some(first.clone());
    }
    let mut paths = declared?.iter().filter(|f| target.declares(f));
    let one = paths.next()?;
    paths.all(|path| path == one).then(|| one.clone())
}

#[cfg(test)]
#[path = "sole_source_tests.rs"]
mod tests;
