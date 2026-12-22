use super::*;

#[test]
fn library_loads() {
    assert!(all().len() > 300);
    for id in ["sword", "cross_maltese", "mullet", "lion_rampant", "eagle"] {
        assert!(get(id).is_some(), "{id}");
    }
}
