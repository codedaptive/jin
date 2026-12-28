// codechi:test zut
use crate::ToolFault;

#[test]
fn no_temp_folder() {
    assert_eq!(crate::NO_TEMP_FOLDER, "no-temp-folder");
    for (name, folder, error, expected_cause, expected_text) in [
        (
            "not a directory", "/var/folders/x/T", "Not a directory",
            "Jin cannot make a scratch home in the temporary folder /var/folders/x/T: Not a directory",
            "4:Jin cannot make a scratch home in the temporary folder /var/folders/x/T: Not a directory\ntool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write",
        ),
        (
            "permission denied", "/tmp", "Permission denied",
            "Jin cannot make a scratch home in the temporary folder /tmp: Permission denied",
            "4:Jin cannot make a scratch home in the temporary folder /tmp: Permission denied\ntool fault: no-temp-folder; slower path: The same command once the temporary folder is one Jin can write",
        ),
    ] {
        let (fault, cause) = ToolFault::no_temp_folder(std::path::Path::new(folder), &std::io::Error::other(error));
        assert_eq!(fault, ToolFault::new("no-temp-folder", "The same command once the temporary folder is one Jin can write"), "{name}");
        assert_eq!(cause, expected_cause, "{name}");
        let text = fault.error(&cause);
        assert_eq!(text, expected_text, "{name}");
        assert_eq!(ToolFault::from_text(&text), Some(fault), "{name}");
        assert_eq!(ToolFault::cause(&text), Some(cause), "{name}");
    }
}
