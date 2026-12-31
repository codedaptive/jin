// codechi:test zut
use crate::no_temp_folder;
use cjin_cases::ToolFault;
use cjin_runner::MetFault;
use cjin_tracer::{NoTempFolder, Traced};
use std::io::ErrorKind;

#[test]
fn no_temp_folder_preserves_the_cause_and_instant() {
    assert_eq!(no_temp_folder(&Traced::default()), None);
    let met = std::time::Instant::now();
    for (folder, kind, message, cause) in [
        ("/tmp/x", ErrorKind::NotADirectory, "Not a directory (os error 20)",
            "Jin cannot make a scratch home in the temporary folder /tmp/x: Not a directory (os error 20)"),
        ("/var/folders/t/T", ErrorKind::PermissionDenied, "Permission denied (os error 13)",
            "Jin cannot make a scratch home in the temporary folder /var/folders/t/T: Permission denied (os error 13)"),
    ] {
        let run = Traced {
            no_temp_folder: Some(NoTempFolder { folder: folder.into(), kind, message: message.into(), met }),
            ..Default::default()
        };
        assert_eq!(no_temp_folder(&run), Some(MetFault {
            fault: ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"),
            cause: cause.into(), met,
        }), "{folder}");
    }
}
