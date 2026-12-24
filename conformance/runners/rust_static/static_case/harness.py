# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Harness: the Rust program that runs the compiled modules and prints what happened, one JSON line for each case."""

import re

from .rust_literal import RustLiteral
from .unsupported import Unsupported

_PRELUDE = r'''#![allow(warnings)]
pub mod sink {
    use std::cell::RefCell;
    thread_local!(static TAPS: RefCell<Vec<String>> = RefCell::new(Vec::new()));
    fn push(value: String) {
        TAPS.with(|taps| taps.borrow_mut().push(value));
    }
    pub fn text(value: &str) -> String {
        let mut out = String::from("\"");
        for c in value.chars() {
            match c {
                '"' | '\\' => {
                    out.push('\\');
                    out.push(c);
                }
                c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    }
    pub trait Show {
        fn show(&self) -> String;
    }
    pub fn value<T: Show>(value: Option<T>) {
        push(value.map_or("null".into(), |v| v.show()));
    }
    pub fn as_f64(value: Option<f64>) {
        push(value.map_or("null".into(), |v| v.to_string()));
    }
    pub fn as_bool(value: Option<bool>) {
        push(value.map_or("null".into(), |v| v.to_string()));
    }
    pub fn as_str(value: Option<&str>) {
        push(value.map_or("null".into(), text));
    }
    thread_local!(static AGAIN: std::cell::Cell<Option<fn()>> = std::cell::Cell::new(None));
    thread_local!(static INNER: RefCell<Vec<String>> = RefCell::new(Vec::new()));
    pub fn set_run_again(run: Option<fn()>) {
        AGAIN.with(|again| again.set(run));
    }
    /// Runs the pipeline of the case again, once: the inner run does not run it a third time.
    pub fn run_again() {
        if let Some(run) = AGAIN.with(|again| again.take()) {
            run();
        }
    }
    pub fn inner(state: String) {
        INNER.with(|inner| inner.borrow_mut().push(state));
    }
    pub fn take_inner() -> Vec<String> {
        INNER.with(|inner| std::mem::take(&mut *inner.borrow_mut()))
    }
    pub fn take() -> Vec<String> {
        TAPS.with(|taps| std::mem::take(&mut *taps.borrow_mut()))
    }
}
/// A small executor for the async modules: the crate brings none. A step pauses once, so that it really stops.
pub mod exec {
    use std::future::Future;
    use std::pin::Pin;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    const VTABLE: RawWakerVTable = RawWakerVTable::new(|_| RawWaker::new(std::ptr::null(), &VTABLE), |_| {}, |_| {}, |_| {});
    pub fn block_on<F: Future>(future: F) -> F::Output {
        // SAFETY: each function of the table ignores its pointer.
        let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
        let mut context = Context::from_waker(&waker);
        let mut future = std::pin::pin!(future);
        loop {
            if let Poll::Ready(out) = future.as_mut().poll(&mut context) {
                return out;
            }
        }
    }
    pub struct Pause(bool);
    impl Future for Pause {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
            if self.0 {
                return Poll::Ready(());
            }
            self.0 = true;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
    pub fn pause() -> Pause {
        Pause(false)
    }
}
fn list(items: &[String]) -> String {
    format!("[{}]", items.join(","))
}
fn texts<S: AsRef<str>>(items: impl Iterator<Item = S>) -> String {
    list(&items.map(|item| sink::text(item.as_ref())).collect::<Vec<_>>())
}
struct Log(Vec<String>);
'''

_CASE = r'''
#[path = "case_{index}_compiled.rs"]
mod c{index};
impl<D> c{index}::Observer<D> for Log {{
    fn before(&mut self, step: Option<&'static str>, _: &D) {{
        self.0.push(format!("before:{{}}", step.unwrap_or("")));
    }}
    fn after(&mut self, step: Option<&'static str>, _: &D) {{
        self.0.push(format!("after:{{}}", step.unwrap_or("")));
    }}
    fn on_error(&mut self, step: Option<&'static str>, _: &c{index}::StepError, _: &D) {{
        self.0.push(format!("error:{{}}", step.unwrap_or("")));
    }}
}}
fn again_{index}() {{
    {uses}
    let input = c{index}::{data} {{ {again} ..Default::default() }};
    let mut state = c{index}::RunState::default();
    let _ = c{index}::run_observed(&input, &mut state);
    sink::inner(format!(
        "{{{{\"executed\":{{}},\"skipped\":{{}},\"errors\":{{}}}}}}",
        texts(state.executed.iter()),
        texts(state.skipped.iter()),
        texts(state.errors.iter().map(|(step, _)| step)),
    ));
}}
fn case_{index}() {{
    {uses}
    let input = c{index}::{data} {{ {values} ..Default::default() }};
    let before = input.clone();
    let mut seen = (c{index}::RunState::default(), Log(Vec::new()));
    sink::set_run_again(Some(again_{index}));
    let ran = c{index}::run_observed(&input, &mut seen);
    sink::set_run_again(None);
    let mut fields: Vec<String> = Vec::new();
    let error = match &ran {{
        Ok(out) => {{
            {outputs}
            "null".to_string()
        }}
        Err(error) => sink::text(&error.to_string()),
    }};
    println!(
        "{{{{\"index\":{index},\"error\":{{}},\"fields\":{{{{{{}}}}}},\"executed\":{{}},\"skipped\":{{}},\"errors\":{{}},\"hooks\":{{}},\"taps\":{{}},\"same\":{{}},\"inner\":{{}}}}}}",
        error,
        fields.join(","),
        texts(seen.0.executed.iter()),
        texts(seen.0.skipped.iter()),
        texts(seen.0.errors.iter().map(|(step, _)| step)),
        texts(seen.1 .0.iter()),
        list(&sink::take()),
        input == before,
        list(&sink::take_inner()),
    );
}}
'''

# The case of an async module: the same checks, with the async observer and run, run on the executor.
_ASYNC_CASE = r'''
#[path = "case_{index}_compiled.rs"]
mod c{index};
impl<D> c{index}::AsyncObserver<D> for Log {{
    fn before<'a>(&'a mut self, step: Option<&'static str>, _: &'a D) -> c{index}::ObserverFuture<'a> {{
        Box::pin(async move {{ self.0.push(format!("before:{{}}", step.unwrap_or(""))); }})
    }}
    fn after<'a>(&'a mut self, step: Option<&'static str>, _: &'a D) -> c{index}::ObserverFuture<'a> {{
        Box::pin(async move {{ self.0.push(format!("after:{{}}", step.unwrap_or(""))); }})
    }}
    fn on_error<'a>(&'a mut self, step: Option<&'static str>, _: &'a c{index}::StepError, _: &'a D) -> c{index}::ObserverFuture<'a> {{
        Box::pin(async move {{ self.0.push(format!("error:{{}}", step.unwrap_or(""))); }})
    }}
}}
fn again_{index}() {{
    {uses}
    let input = c{index}::{data} {{ {again} ..Default::default() }};
    let mut state = c{index}::RunState::default();
    let _ = exec::block_on(c{index}::run_observed_async(&input, &mut state));
    sink::inner(format!(
        "{{{{\"executed\":{{}},\"skipped\":{{}},\"errors\":{{}}}}}}",
        texts(state.executed.iter()),
        texts(state.skipped.iter()),
        texts(state.errors.iter().map(|(step, _)| step)),
    ));
}}
fn case_{index}() {{
    {uses}
    let input = c{index}::{data} {{ {values} ..Default::default() }};
    let before = input.clone();
    let mut seen = (c{index}::RunState::default(), Log(Vec::new()));
    sink::set_run_again(Some(again_{index}));
    let ran = exec::block_on(c{index}::run_observed_async(&input, &mut seen));
    sink::set_run_again(None);
    let mut fields: Vec<String> = Vec::new();
    let error = match &ran {{
        Ok(out) => {{
            {outputs}
            "null".to_string()
        }}
        Err(error) => sink::text(&error.to_string()),
    }};
    println!(
        "{{{{\"index\":{index},\"error\":{{}},\"fields\":{{{{{{}}}}}},\"executed\":{{}},\"skipped\":{{}},\"errors\":{{}},\"hooks\":{{}},\"taps\":{{}},\"same\":{{}},\"inner\":{{}}}}}}",
        error,
        fields.join(","),
        texts(seen.0.executed.iter()),
        texts(seen.0.skipped.iter()),
        texts(seen.0.errors.iter().map(|(step, _)| step)),
        texts(seen.1 .0.iter()),
        list(&sink::take()),
        input == before,
        list(&sink::take_inner()),
    );
}}
'''

_SHOW_VALUE = r'''
impl sink::Show for c{index}::Value {{
    fn show(&self) -> String {{
        use c{index}::Value;
        match self {{
            Value::Null => "null".into(),
            Value::Bool(v) => v.to_string(),
            Value::Number(v) => v.to_string(),
            Value::String(v) => sink::text(v),
            Value::List(v) => list(&v.iter().map(sink::Show::show).collect::<Vec<_>>()),
            Value::Map(v) => format!(
                "{{{{{{}}}}}}",
                v.iter().map(|(k, v)| format!("{{}}:{{}}", sink::text(k), sink::Show::show(v))).collect::<Vec<_>>().join(",")
            ),
        }}
    }}
}}
'''

_SHOW = {"Value": "sink::Show::show(v)", "f64": "v.to_string()", "bool": "v.to_string()", "String": "sink::text(v)"}


# cup: allow-plain text of the Rust program; BuildAndRunFilter is the step that uses it
class Harness:
    def __init__(self):
        self.literal = RustLiteral()

    def case(self, index, case, module) -> tuple:
        """The code that runs one module, and the keys that its struct has."""
        data = re.search(r"pub struct (\w+Data) \{", module).group(1)
        body = module.split(f"pub struct {data} {{", 1)[1].split("\n}", 1)[0]
        fields = re.findall(r'/// The key "(.*?)"\.\s+pub (\w+): Option<(\w+)>,', body)
        values, outputs = [], []
        for key, field, kind in fields:
            if key in case["input"]:
                values.append(self.field(key, field, kind, case["input"][key]))
            name = self.literal.text(key)
            outputs.append(f"if let Some(v) = &out.{field} {{\n                fields.push(format!(\"{{}}:{{}}\", "
                           f"sink::text({name}), {_SHOW[kind]}));\n            }}")
        inner = self.inner_input(case["steps"])
        again = [self.field(key, field, kind, inner[key]) for key, field, kind in fields if key in inner]
        if "pub cup_other:" in module:
            # The compiled to_dict gives the keys that no step names, so the input has them here.
            values.append(self.others(fields, case["input"]))
            again.append(self.others(fields, inner))
        has_value = "pub enum Value {" in module
        template = _ASYNC_CASE if "pub async fn run_observed_async" in module else _CASE
        code = template.format(index=index, data=data, values=" ".join(values), again=" ".join(again),
                            uses=f"use c{index}::{{Map, Value}};" if has_value else "",
                            outputs="\n            ".join(outputs))
        if has_value:
            code += _SHOW_VALUE.format(index=index)
        return code, [key for key, _field, _kind in fields]

    def field(self, key, field, kind, value) -> str:
        """One field of the input struct."""
        if kind == "Value":
            made = self.literal.any(value)
        elif {"bool": "bool", "number": "f64", "text": "String"}.get(self.literal.kind(value)) == kind:
            made = self.literal.of(value) + (".to_string()" if kind == "String" else "")
        else:
            raise Unsupported(f"the compiler types the key {key!r} as {kind}, and the input gives another type")
        return f"{field}: Some({made}),"

    def others(self, fields, given) -> str:
        """The field of the input struct for the keys that no step names."""
        named = {key for key, _field, _kind in fields}
        pairs = ", ".join(f"({self.literal.text(key)}, {self.literal.any(value)})"
                          for key, value in given.items() if key not in named)
        return f"cup_other: Map::from([{pairs}])," if pairs else ""

    def inner_input(self, steps) -> dict:
        """The input of the run that a run_again step starts."""
        return next((step["input"] for step in steps if step.get("op") == "run_again"), {})

    def program(self, codes) -> str:
        calls = "".join(f"    case_{index}();\n" for index in codes)
        return _PRELUDE + "".join(codes.values()) + f"\nfn main() {{\n{calls}}}\n"
