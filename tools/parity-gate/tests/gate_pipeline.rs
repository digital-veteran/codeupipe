use codeupipe::{Payload, Pipeline};
use parity_gate::gate_pipeline::GatePipeline;

#[test]
fn the_gate_stops_at_the_first_check_that_fails() {
    let mut input = Payload::new();
    input.insert("root", "/no/such/directory");
    let pipeline = Pipeline::named(GatePipeline);
    assert!(pipeline.run(&input).is_err());
    assert!(pipeline.state().executed().is_empty());
}
