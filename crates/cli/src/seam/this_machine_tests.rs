use super::this_machine::this_machine;

#[test]
fn machine_label_is_the_first_twelve_hex_digits_of_the_host_digest() {
    assert_eq!(this_machine("abc"), "ba7816bf8f01");
}
