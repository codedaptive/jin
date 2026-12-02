use super::id_of_text;

#[test]
fn the_id_is_the_first_16_hex_of_the_sha256() {
    // sha256("abc") = ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
    assert_eq!(id_of_text("abc"), "ba7816bf8f01cfea");
    // printf '{"foo":1}' | shasum -a 256
    assert_eq!(id_of_text(r#"{"foo":1}"#), "37a76343c8e3c695");
}
