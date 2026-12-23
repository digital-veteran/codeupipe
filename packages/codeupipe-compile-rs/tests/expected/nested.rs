//! Written by codeupipe-compile from CheckoutPipeline. Do not edit it: compile again.
//!
//! Plain Rust, with no codeupipe: a struct with one field for each key that
//! the steps use, and one function for each step. It has no State and no
//! Hooks. A Tap failure does not stop the run.
/// The error of a step.
pub type StepError = Box<dyn std::error::Error + Send + Sync>;
/// The data of CheckoutPipeline: one field for each key that its steps use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CheckoutData {
    /// The key "price".
    pub price: Option<f64>,
}
/// HasPricePredicate
fn cup_01_when_has_price_predicate(payload: &CheckoutData) -> bool {
    payload.price.is_some()
}
/// DiscountFilter
fn cup_01_discount_filter(payload: &mut CheckoutData) -> Result<(), StepError> {
    let price = payload.price.unwrap_or(0.0);
    payload.price = Some(::core::convert::Into::into(price * (1.0 - 0.25)));
    Ok(())
}
/// FlatFeeFilter
fn cup_02_flat_fee_filter(payload: &mut CheckoutData) -> Result<(), StepError> {
    let price = payload.price.unwrap_or(0.0);
    if price < 0.0 {
        return Err("a price is not negative".into());
    }
    payload.price = Some(::core::convert::Into::into(price + 2.0));
    Ok(())
}
/// Runs the steps of CheckoutPipeline, in order, on a copy of `input`.
pub fn run(input: &CheckoutData) -> Result<CheckoutData, StepError> {
    let mut payload = input.clone();
    if cup_01_when_has_price_predicate(&payload) {
        cup_01_discount_filter(&mut payload)?;
    }
    cup_02_flat_fee_filter(&mut payload)?;
    Ok(payload)
}
