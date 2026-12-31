// codechi:test zit
use super::copies::copies;
use super::parse_report::parse_report;
use super::report_record::ReportRecord;
use std::path::Path;

fn tool(original: &Path, copy: &str) -> ReportRecord {
    ReportRecord::Tool { pid: 7, original: original.into(), copy: Ok(copy.into()) }
}

#[test]
fn denial_keeps_the_reason_and_resolves_the_original() {
    let expected = ReportRecord::Tool { pid: 7, original: "/w/tool".into(), copy: Err("cannot sign".into()) };
    assert_eq!(parse_report(b"D7\0cannot sign\0/w\0tool\0", false), (vec![expected], true, false));
}

#[test]
fn hardened_launch_pairs_image_with_installed_path() {
    let expected = tool(Path::new("/w/tool"), "/tools/.hardened/key/tool");
    assert_eq!(parse_report(b"Y7\0/tools/.hardened/key/tool\0/w\0tool\0", false), (vec![expected], true, false));
}

#[test]
fn changed_installed_bytes_invalidate_a_single_copy() {
    let path = std::env::current_exe().unwrap();
    let image = tool(&path, "/tools/.hardened/old/tool");
    let mut unseen = Vec::new();
    let result = copies(vec![(1, vec![image])], &mut unseen);
    assert_eq!(result[&path], Err("the installed program changed during the run".into()));
    assert_eq!(unseen[0].program, path);
    assert_eq!(unseen[0].why, crate::UnseenWhy::TracerCannotStart(Some("the installed program changed during the run".into())));
}

#[test]
fn different_copies_for_one_original_invalidate_the_run() {
    let path = Path::new("/w/tool");
    let a = tool(path, "/tools/.hardened/one/tool");
    let b = tool(path, "/tools/.hardened/two/tool");
    let mut unseen = Vec::new();
    let result = copies(vec![(1, vec![a]), (2, vec![b])], &mut unseen);
    assert_eq!(result[path], Err("the program changed during the run".into()));
    assert_eq!(unseen.len(), 1);
    assert_eq!(unseen[0].why, crate::UnseenWhy::TracerCannotStart(Some("the program changed during the run".into())));
}
