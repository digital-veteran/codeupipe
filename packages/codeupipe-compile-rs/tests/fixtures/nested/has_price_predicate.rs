use codeupipe::{Payload, Predicate};

pub struct HasPricePredicate;

impl Predicate for HasPricePredicate {
    fn test(&self, payload: &Payload) -> bool {
        payload.has("price")
    }
}
