use super::NotFinite;

#[test]
fn it_reads_name_is_not_a_finite_number() {
    assert_eq!(NotFinite { name: "latency".into() }.to_string(), "latency is not a finite number");
}
