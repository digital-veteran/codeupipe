<!-- Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe. -->
# Languages

A language that is added to the suite has its own files, so that no shared
file has a line for each language:

| File | Read by | Contents |
|---|---|---|
| `languages/<lang>.json` | `run.py`, `bench.py` | Its targets |
| `languages/<lang>_example.py` | `examples.py` | `languages(tools)`: `{name: function(work)}`, which gives what the live and the compiled pricing example print |
| `languages/<lang>.md` | You | Its part of [API.md](../API.md), "Runtimes", and of the list of targets in the [README](../README.md) |
| `add/languages/<lang>.json` | `add.py` | The files that each case of `codeupipe add` expects |
| `add/targets/<lang>.json` | `add.py` | How to run the command ([ADD.md](../ADD.md)) |

Its CI is in `.github/workflows/<lang>.yml`. The other shared files that
change are the list of packages in the README of the repository, and, on `dev`,
the table in [ROADMAP.md](../../ROADMAP.md).

Python, TypeScript, Rust and Go came before this folder. Their targets are in
`run.py`, and their notes in those documents.

## A target

| Key | Meaning |
|---|---|
| `cmd`, `env` | How to start the runner. `{repo}` and `{python}` are filled in |
| `tools` | The commands that the machine must have. With no target named, one that lacks a tool is left out |
| `plays` | The `needs` of the cases that this target can play: `sync_refusal`, `async_steps` |
| `bench` | The argument that takes the place of the last one, to time the scenarios |
