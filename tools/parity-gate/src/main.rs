use codeupipe::{Payload, Pipeline};
use parity_gate::gate_pipeline::GatePipeline;

// cup: allow-plain the entry point: it builds the input and runs the pipeline
fn main() {
    let mut input = Payload::new();
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    input.insert("root", root.as_str());
    let pipeline = Pipeline::named(GatePipeline);
    let result = pipeline.run(&input);
    println!("passed: {}", pipeline.state().executed().join(", "));
    if let Err(error) = result {
        eprintln!("gate failed: {error}");
        std::process::exit(1);
    }
}
