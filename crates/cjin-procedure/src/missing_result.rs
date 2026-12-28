use crate::unstored_results::unstored_results;
use cjin_discovery::MissingStore;
use cjin_store::Receipt;

pub(crate) fn missing_result(missing: &MissingStore, receipt: &Receipt) -> Option<String> {
    let Some(unstored) = unstored_results(missing, receipt) else {
        return Some("the store cannot be used, so the results it holds cannot be checked".into());
    };
    unstored.first().map(|(test, gone)| {
        let state = if *gone { "is no longer stored" } else { "cannot be read" };
        format!("the result it holds for {test} {state}")
    })
}
