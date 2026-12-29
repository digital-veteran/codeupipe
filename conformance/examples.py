# Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
"""Compile the pricing example of each language, run it, and compare it with the live example.

    python conformance/examples.py                 # all of them
    python conformance/examples.py rust go
    python conformance/examples.py rust-async      # the pricing example with an async step, run_async

For each language the compiled module must be written, must build, and must
print the same ``audit:`` and ``result:`` lines as the example does with
codeupipe. A language that is named and cannot run is a failure.
"""

import importlib.util
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

REPO = pathlib.Path(__file__).resolve().parents[1]
PRICE, QTY = "100.0", "12"  # the input that each example gives

PY_DRIVER = """import sys
sys.path.insert(0, sys.argv[1])
from steps import run
print("result:  ", run({{"price": {price}, "qty": {qty}}}))
"""
TS_DRIVER = """import {{ run }} from "./pricing.ts";
console.log("result:  ", await run({{ price: {price}, qty: {qty} }}));
"""
RUST_DRIVER = """mod pricing;
fn main() {{
    let input = pricing::PricingData {{ price: Some({price}), qty: Some({qty}f64), ..Default::default() }};
    println!("result:   {{:?}}", pricing::run(&input).unwrap().to_dict());
}}
"""
RUST_ASYNC_DRIVER = """mod pricing;
use std::future::Future;
use std::pin::pin;
use std::task::{{Context, Poll, RawWaker, RawWakerVTable, Waker}};
fn block_on<F: Future>(future: F) -> F::Output {{
    const VTABLE: RawWakerVTable = RawWakerVTable::new(|_| RawWaker::new(std::ptr::null(), &VTABLE), |_| {{}}, |_| {{}}, |_| {{}});
    // SAFETY: each function of the table ignores its pointer.
    let waker = unsafe {{ Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) }};
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {{
        if let Poll::Ready(out) = future.as_mut().poll(&mut context) {{
            return out;
        }}
    }}
}}
fn assert_send<T: Send>(_: &T) {{}}
// A run with a generic observer is Send, so a library can spawn it on a threaded executor.
fn spawnable<O: pricing::AsyncObserver<pricing::PricingData>>(input: &pricing::PricingData, observer: &mut O) {{
    assert_send(&pricing::run_observed_async(input, observer));
}}
fn main() {{
    let input = pricing::PricingData {{ price: Some({price}), qty: Some({qty}f64), ..Default::default() }};
    spawnable(&input, &mut ());
    println!("result:   {{:?}}", block_on(pricing::run_async(&input)).unwrap().to_dict());
}}
"""
GO_DRIVER = """package main

import (
    "context"
    "fmt"

    "cupexample/pricing"
)

func main() {{
    out, err := pricing.Run(context.Background(), pricing.PricingData{{Price: pricing.Some({price}), Qty: pricing.Some(float64({qty}))}})
    if err != nil {{
        panic(err)
    }}
    fmt.Println("result:  ", out.ToDict())
}}
"""


# cup: allow-plain the entry of the script: it runs one command
def output(command, cwd=REPO):
    program = shutil.which(command[0]) or command[0]
    env = {**os.environ, "PYTHONPATH": str(REPO / "packages/codeupipe")}
    # The output goes to a file. A build tool such as Gradle leaves a process behind that, on Windows, keeps the pipe
    # of its parent open, and the read of a pipe ends only when every process closes it.
    with tempfile.TemporaryFile("w+", encoding="utf-8") as out, tempfile.TemporaryFile("w+", encoding="utf-8") as err:
        ran = subprocess.run([program, *map(str, command[1:])], cwd=cwd, env=env, stdout=out, stderr=err)
        out.seek(0)
        err.seek(0)
        if ran.returncode != 0:
            raise RuntimeError("%s failed:\n%s%s" % (" ".join(map(str, command)), out.read(), err.read()))
        return out.read()


def printed(text):
    return [line.rstrip() for line in text.splitlines() if line.startswith(("audit:", "result:"))]


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def python(work):
    live = output([sys.executable, "-m", "examples.pricing"])
    output([sys.executable, "-m", "codeupipe.compile", "examples.pricing.pricing_pipeline:PricingPipeline",
            "--out", work / "out"])
    write(work / "driver.py", PY_DRIVER.format(price=PRICE, qty=QTY))
    return live, output([sys.executable, work / "driver.py", work / "out" / "src"])


def typescript(work):
    live = output(["node", "packages/codeupipe-ts/examples/pricing/main.ts"])
    output(["node", "packages/codeupipe-compile-ts/src/cli.ts",
            "packages/codeupipe-ts/examples/pricing/pricing-pipeline.ts:PricingPipeline", "--out", work / "pricing.ts"])
    write(work / "driver.ts", TS_DRIVER.format(price=PRICE, qty=QTY))
    return live, output(["node", work / "driver.ts"], cwd=work)


# cup: allow-plain one language of the script
def rust(work):
    live = output(["cargo", "run", "-q", "-p", "codeupipe", "--example", "pricing"])
    output(["cargo", "run", "-q", "--locked", "--manifest-path", "packages/codeupipe-compile-rs/Cargo.toml", "--",
            "packages/codeupipe-rs/examples/pricing", "PricingPipeline", "--out", work / "pricing.rs"])
    write(work / "main.rs", RUST_DRIVER.format(price=PRICE, qty=QTY))
    program = work / ("example.exe" if os.name == "nt" else "example")
    output(["rustc", "--edition", "2021", "-o", program, work / "main.rs"], cwd=work)
    return live, output([program], cwd=work)


# cup: allow-plain one language of the script: the pricing example with an async step, run with run_async
def rust_async(work):
    live = output(["cargo", "run", "-q", "--offline", "-p", "codeupipe", "--example", "pricing_async"])
    output(["cargo", "run", "-q", "--locked", "--manifest-path", "packages/codeupipe-compile-rs/Cargo.toml", "--",
            "packages/codeupipe-rs/examples/pricing_async", "PricingPipeline", "--out", work / "pricing.rs"])
    write(work / "main.rs", RUST_ASYNC_DRIVER.format(price=PRICE, qty=QTY))
    program = work / ("example_async.exe" if os.name == "nt" else "example_async")
    output(["rustc", "--edition", "2021", "-o", program, work / "main.rs"], cwd=work)
    return live, output([program], cwd=work)


def go(work):
    live = output(["go", "run", "./examples/pricing"], cwd=REPO / "packages/codeupipe-go")
    write(work / "pricing" / "pricing.go", "")
    output(["go", "run", "./codeupipe-compile", REPO / "packages/codeupipe-go/examples/pricing", "PricingPipeline",
            "--package", "pricing", "--out", work / "pricing" / "pricing.go"],
           cwd=REPO / "packages/codeupipe-compile-go")
    write(work / "go.mod", "module cupexample\n\ngo 1.22\n")
    write(work / "main.go", GO_DRIVER.format(price=PRICE, qty=QTY))
    return live, output(["go", "run", "."], cwd=work)


LANGUAGES = {"python": python, "typescript": typescript, "rust": rust, "rust-async": rust_async, "go": go}


# cup: allow-plain finds the languages that have a file of their own
def add_languages():
    """languages/<lang>_example.py has ``languages(tools)``: {name: function(work)} (languages/README.md)."""
    for path in sorted((REPO / "conformance/languages").glob("*_example.py")):
        spec = importlib.util.spec_from_file_location(path.stem, path)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        LANGUAGES.update(module.languages(sys.modules[__name__]))


add_languages()


# cup: allow-plain the entry of the script
def main(names):
    unknown = [name for name in names if name not in LANGUAGES]
    if unknown:
        print("unknown language: %s. The languages are: %s" % (", ".join(unknown), ", ".join(LANGUAGES)))
        return 2
    failed = 0
    for name in names or LANGUAGES:
        with tempfile.TemporaryDirectory(prefix="cup-example-") as folder:
            try:
                live, compiled = map(printed, LANGUAGES[name](pathlib.Path(folder).resolve()))
            except (RuntimeError, OSError) as error:
                print("FAIL %s: %s" % (name, error))
                failed += 1
                continue
        if live == compiled and len(live) == 2:
            print("ok   %s: the compiled example prints what the live one does" % name)
        else:
            print("FAIL %s:\n  live     %s\n  compiled %s" % (name, live, compiled))
            failed += 1
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
