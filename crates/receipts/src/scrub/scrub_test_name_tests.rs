use super::scrub_test_name;

#[test]
fn a_plain_test_name_is_unchanged() {
    assert_eq!(scrub_test_name("tests::parse::assertion_failed_left_right"), "tests::parse::assertion_failed_left_right");
    assert_eq!(scrub_test_name("tests::auth::login_works"), "tests::auth::login_works");
    assert_eq!(
        scrub_test_name("launchers_tests::the_table_holds_the_seven_launchers_of_spec_s10_in_order"),
        "launchers_tests::the_table_holds_the_seven_launchers_of_spec_s10_in_order"
    );
}

#[test]
fn a_name_holding_a_token_becomes_its_hash() {
    // printf '%s' 'token=ghp_16C7e42F292c6912E7710c838347Ae178B4a' | shasum -a 256
    assert_eq!(scrub_test_name("token=ghp_16C7e42F292c6912E7710c838347Ae178B4a"), "secret-d444f7a93c01db1a");
    // printf '%s' 'auth_ghp_16C7e42F292c6912E7710c838347Ae178B4a' | shasum -a 256
    assert_eq!(scrub_test_name("auth_ghp_16C7e42F292c6912E7710c838347Ae178B4a"), "secret-86201b491c19632f");
}

#[test]
fn a_name_holding_a_spaced_secret_value_becomes_its_hash() {
    // printf '%s' 'case_password: hunter2' | shasum -a 256
    assert_eq!(scrub_test_name("case_password: hunter2"), "secret-64ea2291f79c759c");
}

#[test]
fn the_same_name_always_gives_the_same_hash() {
    // printf '%s' 'password=hunter2' | shasum -a 256
    assert_eq!(scrub_test_name("password=hunter2"), "secret-42c842031e73fa74");
    assert_eq!(scrub_test_name("password=hunter2"), "secret-42c842031e73fa74");
}
