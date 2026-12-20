// codechi:test zut
#[path = "../../../tracelib/macos/entitlements.rs"]
mod entitlements;

const ALLOW: &str = "com.apple.security.cs.allow-dyld-environment-variables";
const DISABLE: &str = "com.apple.security.cs.disable-library-validation";

fn field(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut bytes = vec![tag];
    if value.len() >= 128 { bytes.push(0x81); }
    bytes.push(u8::try_from(value.len()).unwrap());
    bytes.extend_from_slice(value);
    bytes
}

fn der(disable: u8) -> Vec<u8> {
    let mut entries = Vec::new();
    for (key, value) in [(ALLOW, vec![1, 1, 255]), ("ignored", vec![2, 1, 1]), (DISABLE, vec![1, 1, disable])] {
        let mut pair = field(12, key.as_bytes());
        pair.extend(value);
        entries.extend(field(0x30, &pair));
    }
    let mut app = vec![2, 1, 1];
    app.extend(field(0xb0, &entries));
    field(0x70, &app)
}

#[test]
fn entitlements_only_grant_top_level_boolean_keys() {
    let xml = |entries: &str| format!(r#"<?xml version="1.0"?>
        <!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
        <plist version='1.0'><dict><!-- <key>{ALLOW}</key><true/> -->{entries}</dict></plist>"#).into_bytes();
    let mut truncated = der(255);
    truncated.pop();
    let mut failures = Vec::new();
    for (name, kind, data, expected) in [
        ("absent", 5, xml(""), (false, false)),
        ("both", 5, xml(&format!("<key>{ALLOW}</key><true/><key>{DISABLE}</key><true />")), (true, true)),
        ("false", 5, xml(&format!("<key>{ALLOW}</key><false/><key>{DISABLE}</key><true/>")), (false, true)),
        ("nested", 5, xml(&format!("<key>other</key><array><dict><key>{DISABLE}</key><true/></dict>
            <string>text</string><integer>1</integer><data/><real>1.5</real><date/></array>
            <key>{ALLOW}</key><true/><key>{DISABLE}</key><string>true</string>")), (true, false)),
        ("escaped suffix", 5, xml(&format!("<key>{ALLOW}&amp;</key><true/>")), (false, false)),
        ("numeric entity", 5, xml("<key>com&#x2e;apple.security.cs.disable-library-validation</key><true/>"), (false, true)),
        ("malformed", 5, xml(&format!("<key>{ALLOW}</key><true/><key>other</key><array></dict>")), (false, false)),
        ("DER both", 7, der(255), (true, true)),
        ("DER false", 7, der(0), (true, false)),
        ("DER truncated", 7, truncated, (false, false)),
    ] {
        let actual = entitlements::entitlements(kind, &data);
        if actual != expected { failures.push(format!("{name}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
