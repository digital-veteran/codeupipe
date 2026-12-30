// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use std::path::Path;

use codeupipe::{Filter, StepError};

use crate::add_run::AddRun;
use crate::refusal::Refusal;

/// Where the component file and the test file go.
///
/// Reads `directory` (relative to the root) and `snake`. Writes
/// `component_path` (`src/pricing/discount_filter.rs`) and `test_path`
/// (`tests/discount_filter.rs`), with `/` between the parts, as the contract
/// prints them. A directory that goes out of the root, or that cannot be a
/// module, such as `my-dir` or `type`, is refused with exit code 2. So is
/// `tests`, where the component and its test would be one file.
pub struct PlanFilesFilter;

impl Filter<AddRun> for PlanFilesFilter {
    fn call(&self, run: &mut AddRun) -> Result<(), StepError> {
        let directory = if run.directory.is_empty() {
            "."
        } else {
            run.directory.as_str()
        };
        if Path::new(directory)
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
        {
            return Err(Refusal::usage(format!(
                "The directory `{directory}` cannot be used. It is relative to the root of the project, and does not go out of it."
            ))
            .into());
        }
        if let Some(part) = directory
            .split('/')
            .find(|part| !matches!(*part, "" | ".") && !is_module_name(part))
        {
            return Err(Refusal::usage(format!(
                "The directory `{directory}` cannot be used: `{part}` cannot be the name of a module in Rust."
            ))
            .into());
        }
        run.component_path = join(directory, &format!("{}.rs", run.snake));
        run.test_path = format!("tests/{}.rs", run.snake);
        // Some systems see Tests/ and tests/ as one directory.
        if run.component_path.eq_ignore_ascii_case(&run.test_path) {
            return Err(Refusal::usage(format!(
                "The component {} and its test have the same file: {}. Give the component another directory, such as src.",
                run.type_name, run.component_path
            ))
            .into());
        }
        Ok(())
    }
}

/// The words of the language, which are not the name of a module.
const KEYWORDS: [&str; 51] = [
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Whether `mod name;` can be written.
fn is_module_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_alphanumeric() || c == '_')
        && name != "_"
        && !KEYWORDS.contains(&name)
}

/// `src/pricing` and `discount_filter.rs` give `src/pricing/discount_filter.rs`.
/// `.` and a second `/` add nothing, so the path stays in the project.
// cup: allow-plain a path rule of the contract: it joins text, and is not a step
fn join(directory: &str, file: &str) -> String {
    let mut parts: Vec<&str> = directory
        .split('/')
        .filter(|part| !matches!(*part, "" | "."))
        .collect();
    parts.push(file);
    parts.join("/")
}
