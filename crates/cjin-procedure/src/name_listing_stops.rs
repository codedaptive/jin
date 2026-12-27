use crate::name_messages::name_messages;
use crate::name_stopped_root::name_stopped_root;
use crate::name_uncollected::name_uncollected;
use cjin_discovery::Refused;

pub(crate) fn name_listing_stops(refused: &mut Refused, picked: Option<usize>, findings: &mut Vec<String>) -> Option<(String, String)> {
    let stopped = refused.stopped.as_ref();
    let messages = std::mem::take(&mut refused.messages);
    let first = picked.map(|index| &refused.uncollected[index]);
    let mut gone = refused.fatal.take();
    if gone.is_none() || first.is_none() {
        let roots: Vec<_> = refused.fatal_source.iter().chain(stopped.map(|(source, _, _)| source)).cloned().collect();
        name_messages(messages, &roots, findings);
        findings.append(&mut refused.findings);
        name_stopped_root(gone.as_deref(), stopped, findings);
        let stop = name_uncollected(&refused.uncollected, &|path| first.is_some_and(|file| file.path == path), gone.is_some(), findings);
        return refused.fatal_source.clone().zip(gone).or_else(|| first.zip(stop).map(|(file, text)| (file.source.clone(), text)));
    }

    let mut messages = messages.into_iter().peekable();
    let mut files = refused.uncollected.as_slice();
    let mut stop = None;
    for source in &refused.visited {
        let message = messages.next_if(|line| line.strip_prefix(source.as_str()).is_some_and(|tail| tail.starts_with(": ")));
        match (refused.fatal_source.as_ref() == Some(source), stop.is_some()) {
            (true, false) => stop = gone.take().map(|text| (source.clone(), text)),
            (true, true) => {
                let later = gone.iter().map(|text| text.strip_prefix("1:").unwrap_or(text).to_owned());
                name_messages(later.collect(), &[], findings);
            }
            (false, _) => name_messages(message.into_iter().collect(), &[], findings),
        }
        let count = files.iter().take_while(|file| file.source == *source).count();
        let selected = |path: &str| first.is_some_and(|file| file.source == *source && file.path == path);
        stop = name_uncollected(&files[..count], &selected, stop.is_some(), findings)
            .map(|text| (source.clone(), text)).or(stop);
        files = &files[count..];
    }
    name_messages(messages.collect(), &[], findings);
    findings.append(&mut refused.findings);
    stop
}
