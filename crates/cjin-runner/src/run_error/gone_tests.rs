// codechi:test zut
use crate::RunError;

#[test]
fn gone_names_the_dropped_test() {
    assert_eq!(RunError::gone("p:t"), RunError::Gone {
        message: "dropped p:t: the run of its file collected no test by that id, so it is gone and nothing is stored for it".into(),
    });
}
