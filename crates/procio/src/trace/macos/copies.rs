use super::report_record::ReportRecord;
use std::path::PathBuf;

pub(super) fn copies(
    reports: Vec<(u32, Vec<ReportRecord>)>,
    unseen: &mut Vec<crate::Unseen>,
) -> std::collections::BTreeMap<PathBuf, Result<String, String>> {
    let mut tools = std::collections::BTreeMap::new();
    for event in reports.into_iter().flat_map(|(_, records)| records) {
        let ReportRecord::Tool { original, copy, .. } = event else {
            continue;
        };
        let prior = tools.entry(original).or_insert_with(|| copy.clone());
        if prior.is_ok() && prior != &copy {
            *prior = Err(copy.err().unwrap_or_else(|| "the program changed during the run".into()));
        }
    }
    tools.into_iter().map(|(program, copy)| {
        let result = copy.and_then(|image| {
            let hash = std::fs::read(&program).and_then(|bytes| super::tool_image::content_hash(&bytes));
            match hash {
                Ok(key) if image.parent().is_some_and(|dir| dir.ends_with(&key)) => Ok(key),
                _ => Err("the installed program changed during the run".into()),
            }
        });
        if let Err(reason) = &result {
            if !unseen.iter().any(|u| u.program == program) {
                unseen.push(crate::Unseen {
                    program: program.clone(),
                    why: crate::UnseenWhy::TracerCannotStart(Some(reason.clone())),
                });
            }
        }
        (program, result)
    }).collect()
}
