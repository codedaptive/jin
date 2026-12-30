// codechi:test zit
use super::InitSettings;
use cjin_runner::RunFault;
use std::fs;

#[test]
fn publish_preserves_settings_changed_after_staging() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join(".code-chi");
    fs::create_dir(&folder).unwrap();
    let path = folder.join("jin.toml");
    let original = "# runner settings\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = ['suite']\n";
    let concurrent = b"# another writer\n[[runner]]\nname = 'other'\nkind = 'pytest'\nroots = ['other-suite']\n";
    fs::write(&path, original).unwrap();

    let mut settings = InitSettings::open(dir.path(), true).unwrap();
    settings.add_levels().unwrap();
    fs::write(&path, concurrent).unwrap();

    let result = settings.publish();
    assert!(matches!(&result, Err(RunFault::Failed(message))
        if message.contains(&path.display().to_string()) && message.contains("changed")), "{result:?}");
    assert_eq!(fs::read(&path).unwrap(), concurrent);
    let files = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().path());
    assert!(files.eq([path]), "staging file remains");
}
