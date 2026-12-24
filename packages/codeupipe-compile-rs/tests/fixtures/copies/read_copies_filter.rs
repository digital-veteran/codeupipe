// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
use codeupipe::{Filter, Payload, StepError, Value};

/// Reads each copy as the type that its name ends with, and writes what it saw.
pub struct ReadCopiesFilter;

impl Filter for ReadCopiesFilter {
    fn call(&self, payload: &mut Payload) -> Result<(), StepError> {
        let whole_number_as_number = payload
            .get("whole_number_as_number")
            .and_then(Value::as_f64);
        let whole_number_as_flag = payload.get("whole_number_as_flag").and_then(Value::as_bool);
        let whole_number_as_text = payload.get("whole_number_as_text").and_then(Value::as_str);
        let whole_flag_as_number = payload.get("whole_flag_as_number").and_then(Value::as_f64);
        let whole_flag_as_flag = payload.get("whole_flag_as_flag").and_then(Value::as_bool);
        let whole_flag_as_text = payload.get("whole_flag_as_text").and_then(Value::as_str);
        let whole_text_as_number = payload.get("whole_text_as_number").and_then(Value::as_f64);
        let whole_text_as_flag = payload.get("whole_text_as_flag").and_then(Value::as_bool);
        let whole_text_as_text = payload.get("whole_text_as_text").and_then(Value::as_str);
        let typed_number_as_number = payload
            .get("typed_number_as_number")
            .and_then(Value::as_f64);
        let typed_number_as_flag = payload.get("typed_number_as_flag").and_then(Value::as_bool);
        let typed_number_as_text = payload.get("typed_number_as_text").and_then(Value::as_str);
        let typed_flag_as_number = payload.get("typed_flag_as_number").and_then(Value::as_f64);
        let typed_flag_as_flag = payload.get("typed_flag_as_flag").and_then(Value::as_bool);
        let typed_flag_as_text = payload.get("typed_flag_as_text").and_then(Value::as_str);
        let typed_text_as_number = payload.get("typed_text_as_number").and_then(Value::as_f64);
        let typed_text_as_flag = payload.get("typed_text_as_flag").and_then(Value::as_bool);
        let typed_text_as_text = payload.get("typed_text_as_text").and_then(Value::as_str);
        let whole = format!(
            "{:?}",
            (
                (
                    whole_number_as_number,
                    whole_number_as_flag,
                    whole_number_as_text
                ),
                (whole_flag_as_number, whole_flag_as_flag, whole_flag_as_text),
                (whole_text_as_number, whole_text_as_flag, whole_text_as_text)
            )
        );
        let typed = format!(
            "{:?}",
            (
                (
                    typed_number_as_number,
                    typed_number_as_flag,
                    typed_number_as_text
                ),
                (typed_flag_as_number, typed_flag_as_flag, typed_flag_as_text),
                (typed_text_as_number, typed_text_as_flag, typed_text_as_text)
            )
        );
        payload.insert("saw_whole", whole);
        payload.insert("saw_typed", typed);
        Ok(())
    }
}
