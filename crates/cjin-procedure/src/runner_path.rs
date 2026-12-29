use crate::path_of::path_of;

pub(crate) fn runner_path<'a>(source: &'a str, runner: &str) -> Option<&'a str> {
    source.split_once(':').filter(|(name, _)| *name == runner).and_then(|_| path_of(source))
}
