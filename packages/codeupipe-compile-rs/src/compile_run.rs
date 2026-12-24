// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::PipelineData;

use crate::contract::Contract;
use crate::key_type::KeyType;
use crate::key_use::KeyUse;
use crate::lowered_step::LoweredStep;
use crate::source::Source;
use crate::step::StepPlan;

/// What the compile pipeline carries from step to step: the input, and what
/// each step adds.
#[derive(Clone, Default)]
pub struct CompileRun {
    /// Files or directories with the pipeline and its steps.
    pub paths: Vec<String>,
    /// The name of the type that implements `NamedPipeline`.
    pub pipeline: String,
    /// The parsed files (ReadSourcesFilter).
    pub sources: Vec<Source>,
    /// The name of the compiled struct: `PricingPipeline` gives `PricingData` (ResolvePipelineFilter).
    pub data: String,
    /// Each step, in the order of the pipeline (ResolvePipelineFilter).
    pub steps: Vec<StepPlan>,
    /// The step contract of the pipeline itself (ResolvePipelineFilter).
    pub contract: Contract,
    /// The type of each Hook that the pipeline adds (ResolvePipelineFilter).
    pub hooks: Vec<String>,
    /// True when a step or a Hook waits: the module then runs with `run_async` and `run_observed_async`,
    /// as `Pipeline::run_async` does (ResolvePipelineFilter).
    pub asynchronous: bool,
    /// Each step as a plain function (LowerStepsFilter).
    pub functions: Vec<LoweredStep>,
    /// Each use of a key, in order (LowerStepsFilter).
    pub uses: Vec<KeyUse>,
    /// True when a step takes the Payload as a map (LowerStepsFilter).
    pub snapshot: bool,
    /// True when a step merges a copy into a Payload (LowerStepsFilter).
    pub merges: bool,
    /// The `use` items of the step files that the functions need (LowerStepsFilter).
    pub imports: Vec<syn::ItemUse>,
    /// A function for each text setting, which makes it once (LowerStepsFilter).
    pub constants: Vec<syn::ItemFn>,
    /// Each key with its field and its type, in the order of first use (TypeKeysFilter).
    pub keys: Vec<(String, String, KeyType)>,
    /// The struct that the steps work on when a key is text: `SignupWork`, which borrows the caller's
    /// text. With no text, the steps work on the struct of the data (BorrowTextFilter).
    pub work: Option<String>,
    /// The compiled module (EmitModuleFilter).
    pub module: String,
}

impl PipelineData for CompileRun {}
