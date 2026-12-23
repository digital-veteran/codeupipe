# parity-gate

The checks for the Rust packages, as a codeupipe pipeline: format, clippy,
tests, lint, and conformance. It stops at the first check that fails.

The conformance judge is Python, so install its package first:

```bash
python3 -m venv .venv && . .venv/bin/activate
pip install -e packages/codeupipe
cargo run --manifest-path tools/parity-gate/Cargo.toml -- "$PWD"
```

On Windows (Command Prompt):

```bat
python -m venv .venv
.venv\Scripts\activate
python -m pip install -e packages/codeupipe
cargo run --manifest-path tools/parity-gate/Cargo.toml -- .
```
