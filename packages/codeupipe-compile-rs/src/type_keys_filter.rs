// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
use codeupipe::{Filter, StepError};

use crate::compile_run::CompileRun;
use crate::key_type::KeyType;
use crate::payload_rewriter::PayloadRewriter;
use crate::refusal::Refusal;

/// Gives each key one type, from the reads and the writes that show one, in
/// the order of its first use. A key is any value (`Value`) when two uses give
/// it two types, when a use reads or writes it as one, or when no use shows a
/// plain type.
///
/// A `KeyPredicate`, or a condition of a step contract, asks for a type and gives none: a key that has another type
/// in the steps is any value, so that the answer is that of the live run.
pub struct TypeKeysFilter;

impl Filter<CompileRun> for TypeKeysFilter {
    fn call(&self, run: &mut CompileRun) -> Result<(), StepError> {
        let mut keys: Vec<(String, String, Option<KeyType>)> = Vec::new();
        for key_use in &run.uses {
            let known = keys.iter().position(|(key, ..)| *key == key_use.key);
            let index = match known {
                Some(index) => index,
                None => {
                    keys.push((
                        key_use.key.clone(),
                        PayloadRewriter::field_of(&key_use.key),
                        None,
                    ));
                    keys.len() - 1
                }
            };
            let entry = &mut keys[index];
            let Some(key_type) = key_use.key_type.filter(|_| !key_use.asks) else {
                continue;
            };
            entry.2 = match entry.2 {
                None => Some(key_type),
                Some(before) if before == key_type => Some(before),
                // Two types: the key holds any value, as it can in a Payload.
                Some(_) => Some(KeyType::Any),
            };
        }
        for asked in run.uses.iter().filter(|key_use| key_use.asks) {
            let entry = keys.iter_mut().find(|(key, ..)| *key == asked.key);
            if let (Some(entry), Some(_)) = (entry, asked.key_type) {
                if entry.2 != asked.key_type {
                    entry.2 = Some(KeyType::Any);
                }
            }
        }
        for (key, field, ..) in &keys {
            if let Some(other) = keys
                .iter()
                .find(|(other, other_field, ..)| other != key && other_field == field)
            {
                let what = format!(
                    "The keys \"{key}\" and \"{}\" give the same field `{field}`",
                    other.0
                );
                return Err(Refusal::new(
                    run.uses[0].place.clone(),
                    what,
                    "Give the keys names that differ in letters, digits or _",
                )
                .into());
            }
        }
        run.keys = keys
            .into_iter()
            .map(|(key, field, key_type)| (key, field, key_type.unwrap_or(KeyType::Any)))
            .collect();
        Ok(())
    }
}
