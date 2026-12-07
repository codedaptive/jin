use std::path::Path;

use super::stored_blobs::stored_blobs;
use super::EntriesError;

#[test]
fn stored_blobs_answers_before_git_runs() {
    let read = stored_blobs(Path::new("/nonexistent-req85"));
    let rows: [(&str, Vec<String>, bool); 2] = [("no ids", vec![], true), ("a name, not an id", vec!["HEAD".into()], false)];
    for (case, ids, ok) in rows {
        match read(&ids) {
            Ok(blobs) => assert!(ok && blobs.is_empty(), "{case}: Ok({blobs:?})"),
            Err(error) => assert!(!ok && matches!(error, EntriesError::Git(_)), "{case}: Err({error:?})"),
        }
    }
}
