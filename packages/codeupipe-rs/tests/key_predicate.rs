// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// KeyPredicate: what the shared cases (conformance/cases/key_predicate.json) do not show.
use codeupipe::{KeyPredicate, KeyType};

#[test]
fn it_prints_as_its_question() {
    let typed = KeyPredicate::new("price", KeyType::Number);
    assert_eq!(typed.to_string(), "KeyPredicate(price, number)");
    let untyped = KeyPredicate::new("price", None);
    assert_eq!(untyped.to_string(), "KeyPredicate(price)");
}
