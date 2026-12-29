<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# Languages

A language that is added to the suite has its own files, so that no shared
file has a line for each language:

| File | Read by | Contents |
|---|---|---|
| `languages/<lang>.json` | `run.py`, `bench.py` | Its targets |
| `languages/<lang>_example.py` | `examples.py` | `languages(tools)`: `{name: function(work)}`, which gives what the live and the compiled pricing example print |
| `add/languages/<lang>.json` | `add.py` | The files that each case of `codeupipe add` expects |
| `add/targets/<lang>.json` | `add.py` | How to run the command ([ADD.md](../ADD.md)) |

Python, TypeScript, Rust and Go came before this folder. Their targets are in
`run.py`.

## A target

| Key | Meaning |
|---|---|
| `cmd`, `env`, `cwd` | How to start the runner. `{repo}`, `{python}`, `{exe}` (`.exe` on Windows) and `{pathsep}` are filled in |
| `tools` | The commands that the machine must have. With no target named, one that lacks a tool is left out |
| `needs` | The paths that must exist: what is built before |
| `plays` | The `needs` of the cases that this target can play: `sync_refusal`, `async_steps` |
| `bench` | The argument that takes the place of the last one, to time the scenarios |
