use super::ExitStatus;

#[test]
fn each_status_has_its_fixed_code() {
    assert_eq!(ExitStatus::Proven as u8, 0);
    assert_eq!(ExitStatus::Failed as u8, 1);
    assert_eq!(ExitStatus::Usage as u8, 2);
    assert_eq!(ExitStatus::NotAvailable as u8, 3);
    assert_eq!(ExitStatus::NoTests as u8, 4);
    assert_eq!(ExitStatus::Broke as u8, 5);
    assert_eq!(ExitStatus::Unproven as u8, 6);
    assert_eq!(ExitStatus::Flaky as u8, 7);
}
