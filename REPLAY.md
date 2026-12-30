# Notes for replaying the upstream PRs

# Order at the end of the series (from the owner)
1. Bring every improvement found in the rehearsal into `dev`, and check `dev`.
2. Only then delete `upstream-preview` and make it again from the original's `main`.
3. Replay the PRs from the updated `dev`. Repeat until a pass needs no correction.

# To bring into `dev`
- #3 real KeyPredicate in the Python runner, its unit tests, case with-no-type-the-key-is-only-there
- #4/#6 runners of TypeScript and Rust really wait for an "async" step (dev ignored the flag)
- #5 rust_static compiles the real KeyPredicate; its refusal tests
- #7 Python compiler refuses an async predicate (dev awaited it)
- #9 copies in the TypeScript compiler: a name reused as a parameter broke later writes (bug in dev); runner has real async steps; no FailPredicate (no case uses it)
- #8 live Python and TypeScript refuse an async predicate; check C++, Kotlin and Swift docs say the same
- leftovers of step contracts removed

# What the next replay must have from the start
- #2 windows: test_typescript_target count 11 -> 12 in the same PR
- #2..: run tests/conformance with the TS package installed (CI skips it)
- #3 KeyPredicate: python runner uses the real class; unit tests; extra case with-no-type
- #4 rust async: runners honour "async" on Taps and Valve filters from the start (was fixed in #6)
- #5 rust compiler: real KeyPredicate in rust_static; refusal tests; no `given` settings; coupon -> Value is breaking
- #6 async: ids `async/...`; needs text; same_output_async; cargo fmt on generated modules before push; hook/tap modules stay as written
- all: strip notices, step contract leftovers, fork URLs
- #8 async predicates refused, when added and at run time: goes BEFORE the Python compiler PR
- Python compiler: refuse an async predicate (dev awaited it: compiled != live). No step-contract leftovers (check, _flatten, _add)
- Python compiler PR: only the to_dict case; the `fork` op and payload/a-copy-is-separate go in the TypeScript compiler PR (needs payload.copy lowered)
- #6 should make the TypeScript async steps as own classes (async-*-filter.ts, async-*-tap.ts) from the start; #9 replaced AwaitedFilter and AwaitedTap
- TypeScript compiler: do not rename settingsOf; keep the KeyPredicate refusal tests that dev dropped
- Go compiler: `context`/`time` under another name, `import .`, one name for two packages, `1<<n` in Insert, and the data that observers see when a nested pipeline fails (bugs in dev, with the fixture `edges`)
- When C++, Kotlin and Swift are read: check the same for a failed nested pipeline, and imports with other names
- conformance/examples.py (the pricing example, compiled and live, in each language) was left out of the Python and TypeScript PRs: a small PR of its own after Go
- C++ runtime: a Hook that throws in before(step) or after(step) fails that step and on_error is told, as Python and TypeScript do (dev told nobody). dev has the same gap in the Kotlin and Swift runtimes and in the C++ compiler (cup_watch::step): check the compilers of all three
- C++ JSON reader: refuse -inf, 01, 1. and a half of a \u pair (dev read them)
- C++ compiler: a State that is used again is reset in compiled code; the live run adds to it
- conformance/languages: only what a PR uses. `plays` comes with Kotlin, *_example.py with the C++ compiler, add/languages and add/targets with codeupipe-add
- C++ syntax reader and linter: an endless loop on code that is not complete ("A() : a"), a `/* */` comment over lines in a #define (dev refused valid files), "\" + CRLF in a string, `[]b]` in a glob, a directory that cannot be read, a const_cast with no "(". Run the syntax readers of Kotlin and Swift on damaged files too, with a time limit
- Correction: a compiled module empties the State that it is given. That is right: the contract asks for a new State for each run, and Python and TypeScript do the same
- C++ compiler (dev gave another result without a word): a local, loop name or binding that hides the name of a key; one name in two namespaces, for a key or a function; `shop::rate` beside a local or a member `rate`; a method of a user type with a standard name (`empty`, `size`) and another type; overloads with two types; a name in an inner block; `const int n = 2.5` as a setting; static, mutable or pointer state in a step or its helpers; an observer that throws before or after a step
- C++ compiler (dev wrote code that does not build): keys such as `decltype` and `EOF`, `a::b::k`; and `std::move(a) + "!"` in a constructor was a syntax error
- Do the same probes on the Kotlin and Swift compilers: compile about 60 short steps, run them live and compiled, and compare

## C++ `codeupipe add` PR

Take the package from this PR into `dev`. Faults of the `dev` version that it fixes, each with a test:

- `HTTPGet` and `HttpGet` in one layout: the second was lost, with exit 0. Now refused.
- When the second file could not be written, the first stayed. Now all or none.
- A layout that contains itself by an alias crashed the command.
- Pipelines that share nested pipelines: the search for a loop took exponential time.
- `Inf` and `nan` as names were numbers, `True` was a text, and `!!str 12` was a number.
- `--description --layoutish` was read as `--layout`; a blank line or a backslash and a space in a description.

Same faults in the commands that were there before (own PR, not part of this one):

- Python, TypeScript and Go: `HTTPGet` with `HttpGet` loses one with exit 0, and the search for a loop takes exponential time. Rust was not run for these: check it.
- Go: the second line of a description is outside the comment, so the file does not compile.

Check all of these in the Kotlin and Swift commands before their PRs.

## Windows PR: one more test

`tests/core/test_hook.py::TestTimingHook::test_timing_measurement` (from the original) fails now and then on Windows: it failed
once in the CI of the C++ `add` PR, with 0.0018 s. Likely cause (from the source of asyncio; not reproduced on Linux): it sleeps for 10 ms and asks for 10 ms or more, but asyncio can wake a timer up to
one clock step early, and the step of Windows is 15.6 ms. Fix it in `dev` and in the Windows PR: sleep for more than some clock
steps (0.05 s), measure with `time.perf_counter()`, and ask for 0.01 s.

## Kotlin runtime PR

Take the package from this PR into `dev`. Faults of the `dev` version that it fixes, each with a test:

- A Hook that throws in `before` or `after`: the Hooks were not told, and there was no time in State.
- `Payload.insert` of a deep list or map with a number that is not a Double took exponential time (30 levels did not end).

The README now says that `withTimeout` ends the run as a cancel does. `kotlin.md` in `dev` has old pass counts: they are 45 and 51.
Check in the Swift runtime: the failing Hook, and the time that a deep value takes.
Only what the runtime uses is in this PR: `codeupipe-syntax-kt` has JSON only, and `kotlin_example.py` comes with the compiler.

## Kotlin linter PR

Take `codeupipe-lint-kt` and `codeupipe-syntax-kt` from this PR into `dev`. Faults of the `dev` version that it fixes, each with a test:

- `fun a<b` with no end: an endless loop. `constructor` with no "(" is now passed over (a guard: no crash was seen).
- `$$"..."` (Kotlin 2.2) was read as an older string: a valid file could be refused.
- A mark of the encoding (BOM) at the start of a file hid its package and imports.
- An expression ended after `if (..)` at the end of a line, before `catch` or `finally`, and after `*`: code after it was not checked.
- `java.util.logging.Filter`, written in full, was taken as a codeupipe Filter.
- `--exclude` with `[!]a]` or `[z-a]` stopped the linter.
- A link to a directory was followed, a file given two times was reported two times, and a directory that cannot be read was not reported.

`Supertype` has a new field, `path`. The Kotlin compiler and `add` in `dev` use this reader: check them with it.
Check the same list in the Swift reader and linter.

## Kotlin compiler (#19)

Faults of the `dev` version, each fixed with a test. Bring them into `dev`:

- `Support.kt`: an Observer or Hook that throws in `before` or `after` fails the step, as in the runtime since #17. `cupValue` converts each level once: it took twice the time for each level.
- Names. A constant that a destructured name, a typed or second lambda parameter, or a parameter of a local function hides was still used as the key, or as the type of a value. `Locals.kt` finds these. A local name that hides a setting was missed too.
- `SourceIndex`: a name has the meaning of its own file (its imports, its package, private declarations). Before, the first file with the name won, with no message. A name with two meanings in the one module is refused.
- `$$"a$b"` keys; a comment between a value and its end; `isOpen` with `open`; `3u`; a constant of a companion with the name of one of the file; `when (x) { LOW -> }` and `is Square ->` with declarations of the files.
- An import of a `Duration` of the caller clashed with that of the module: the module writes full names. Names of the library that the module uses are refused for helpers.
- State that can change: arrays, `StringBuffer`, an object with a `var`.
- More than 244 keys made a class that the JVM refuses. The type search had exponential time.
- Refused with no need: `return` on the line before a write, `Keys.TOTAL` as a key, a named setting with a default before it, two steps with one name in two packages.
- Files: links, `build` and hidden directories are not read, and a directory that cannot be read is an error. A package name from `--out when.kt` was a keyword.
- `codeupipe-syntax-kt`: type arguments with a comma ended an expression and a typealias.

Look for the same faults in the Swift compiler: names, Hooks, deep values, type search, generics with commas.

Open: two files with different `import x.*` lines that both have the used name do not build. It is not silent.

## Kotlin `codeupipe add` (#20)

Take `codeupipe-add-kt` from this PR into `dev`. Faults of the `dev` version, each fixed with a test:

- `HTTPGet` and `HttpGet` made two files that are one on Windows and macOS.
- A file that could not be written left the files before it.
- A layout that has itself in it, by an alias, stopped with a stack overflow.
- The search for a loop took exponential time when pipelines share pipelines (40 levels did not end).
- YAML 1.1 types: a component named `On` or `No`, or a description such as `2026-01-02`, was refused.
- `--description --layoutish` was taken as a layout.
- A blank description, or one that ends with a new line, left empty comment lines.
- `src/jvmMain/kotlin/shop` gave the package `jvmMain.kotlin.shop`.
- A pipeline file that is a directory stopped with a stack trace.

Look for the same faults in the Swift `add`.

## Swift runtime (#21)

Take the runtime, the JSON reader and the runner from this PR into `dev`. Faults of the `dev` version, each fixed with a test:

- A Hook that throws in `before` or `after`: the Hooks were not told, and there was no time in State.
- `JsonReader`: a `\ud83d` with another character after it stopped the program (an overflow), and `0x10` and `\u+123` were read.

`swift.md` in `dev` has old pass counts: they are 45 and 51. The deep-value fault of Kotlin is not in Swift.
Only what the runtime uses is in this PR: `codeupipe-syntax-swift` has JSON only.

## Swift linter (#22)

Take `codeupipe-lint-swift` and `codeupipe-syntax-swift` from this PR into `dev`. Faults of the `dev` version, each fixed with a test:

- A function with a `where` clause on more than one line had no body: its code was not checked, or was read as top-level code.
- A mark of the encoding (BOM) hid the first word of a file. A lone `\r` did not end a line.
- `#"""#`, `f(1, /)`, `open(f)`, and `else` or `>` at the end or the start of a line were read wrongly. `a < b, c > d` was one argument.
- Many open brackets, or strings in strings, stopped the program (stack overflow). The limit is 500.
- `text(for: x)` was taken as a loop, and `.state` of an enum as a read of State. A State property of the type was not known in its extension.
- A name was followed past `if let step`, and past a typed closure parameter.
- `--exclude` with many `*` took exponential time, and `[!]a]` was read wrongly.
- A file given two times was reported two times, and a directory that cannot be read was not reported.
- `@unchecked Other.Filter` was taken as a codeupipe Filter.

## Swift compiler (#23)

Take `codeupipe-compile-swift`, the runner `swift_static` and `Scanner.swift` from this PR into `dev`. Faults of the `dev` version, each fixed with a test:

- `Support.swift`, `ModuleWriter.swift`: an Observer or Hook that throws in `before` or `after` fails the step, as in the runtime since #21.
- Names. A constant that a pattern hides ("let (key, n)", "case let .some(key)", "{ key, n in", a typed closure parameter) was still the key, or gave a value its type. The output was wrong with no message. `Locals.swift` finds these names.
- `SourceIndex`: a private declaration of another file was used. Now a name means what it means in its own file.
- An init that sets a member two or three times, or only under a condition, gave a wrong key.
- State that can change was not seen: a static `var` of a helper type, an object that a function makes, or one inside of another type.
- A variable with the name of a directory above the file was taken as a module: `shop.total` became `total`.
- The `#else` of an `#if` was not read, and a step inside of an `#if` was always there.
- `let a = 1, b = 2` was written two times. An enum setting such as `.off` was refused when its case is not the first of its line.
- Operators of the files, and names such as `Duration`, gave a module that does not build. They are refused, as is a `--name` that is not a name.
- The type search had exponential time.
- Files: `.build`, `vendor` and links were read, and a file that is given two times was "declared two times".
- `codeupipe-syntax-swift`: `func a(@)` stopped the program, and `infix operator **` took the next line too.

Open: a tuple with a label such as `isEmpty` or `count` of another type does not build. It is not silent.

## Swift `codeupipe add` (#24)

Take `codeupipe-add-swift` from this PR into `dev`. Faults of the `dev` version, each fixed with a test:

- `HTTPGet` and `HttpGet` made two files that are one on Windows and macOS.
- A file that could not be written left the files before it.
- The search for a loop took exponential time when pipelines share pipelines, and aliases of aliases in a layout did not end.
- A list as a key in the layout stopped the program (Yams).
- YAML 1.1 types: a component named `On` or `No`, or a description such as `2026-01-02`, was refused.
- `--description --layoutish` was taken as a layout.
- A blank description, or one that ends with a new line, left empty comment lines.
- A pipeline file that is a directory was "kept".

## The replay (2026-12-30)

The series was merged again, on `upstream-preview-2`, from `main` at 130bc9c. No pull request needed a code change, and each was green on its first CI run.

| Order | Pull request | Topic | In the rehearsal |
|---|---|---|---|
| 1 | #25 | fix(windows): the tools work on Windows, and CI checks it | #2 |
| 2 | #26 | feat: KeyPredicate in the four runtimes | #3 |
| 3 | #27 | feat(rust)!: run_async, for steps and Hooks that wait | #4 |
| 4 | #28 | feat(compile-rs)!: nested pipelines, State, Hooks, lists and maps, judged by rust:static | #5 |
| 5 | #29 | feat(compile-rs): async steps and Hooks compile to run_async | #6 |
| 6 | #30 | fix(core): refuse an async predicate instead of taking it as true | #8 |
| 7 | #31 | feat(compile): Python compiles async steps to async def run | #7 |
| 8 | #32 | feat(compile-ts): State, Hooks and copies in compiled TypeScript | #9 |
| 9 | #33 | feat(compile-go): add the Go compiler | #11 |
| 10 | #34 | test: run the pricing example of each language compiled | #12 |
| 11 | #35 | feat(cpp): add the C++ runtime | #13 |
| 12 | #36 | feat(lint-cpp): add the C++ linter | #14 |
| 13 | #37 | feat(compile-cpp): add the C++ compiler | #15 |
| 14 | #38 | feat(add-cpp): add codeupipe add for C++ | #16 |
| 15 | #39 | feat(kotlin): add the Kotlin runtime | #17 |
| 16 | #40 | feat(lint-kt): add the Kotlin linter | #18 |
| 17 | #41 | feat(compile-kt): add the Kotlin compiler | #19 |
| 18 | #42 | feat(add-kt): add codeupipe add for Kotlin | #20 |
| 19 | #43 | feat(swift): add the Swift runtime | #21 |
| 20 | #44 | feat(lint-swift): add the Swift linter | #22 |
| 21 | #45 | feat(compile-swift): add the Swift compiler | #23 |
| 22 | #46 | feat(add-swift): add codeupipe add for Swift | #24 |
| 23 | #47 | docs: say what there is now, for each language | new |

What is different from the rehearsal:

- The refusal of async predicates goes before the Python compiler for async steps.
- Fixes that a later pull request made to an earlier one are now in the earlier one: the timing test and the count 12 in the first, the Rust and Python runners in the Rust async one, the async steps of the TypeScript runner in the Rust compiler one, and the Kotlin and Swift scanners in the linter ones.
- The last pull request is new. It changes documents only.

`upstream-preview` is still the rehearsal: this session was not allowed to delete a branch.

## The second replay (2026-12-30)

This is the one to use. The series was merged on `upstream-preview-3`, from `main` at 130bc9c, with the fixes of `codeupipe add` as the first pull request. 24 pull requests, no code change needed, each green on its first CI run. It replaces `upstream-preview-2`.

| Order | Pull request | Topic | In the first replay | In the rehearsal |
|---|---|---|---|---|
| 1 | #51 | fix(add): refuse two components with one file, and layouts that never end | new | new |
| 2 | #52 | fix(windows): the tools work on Windows, and CI checks it | #25 | #2 |
| 3 | #53 | feat: KeyPredicate in the four runtimes | #26 | #3 |
| 4 | #54 | feat(rust)!: run_async, for steps and Hooks that wait | #27 | #4 |
| 5 | #55 | feat(compile-rs)!: nested pipelines, State, Hooks, lists and maps, judged by rust:static | #28 | #5 |
| 6 | #56 | feat(compile-rs): async steps and Hooks compile to run_async | #29 | #6 |
| 7 | #57 | fix(core): refuse an async predicate instead of taking it as true | #30 | #8 |
| 8 | #58 | feat(compile): Python compiles async steps to async def run | #31 | #7 |
| 9 | #59 | feat(compile-ts): State, Hooks and copies in compiled TypeScript | #32 | #9 |
| 10 | #60 | feat(compile-go): add the Go compiler | #33 | #11 |
| 11 | #61 | test: run the pricing example of each language compiled | #34 | #12 |
| 12 | #62 | feat(cpp): add the C++ runtime | #35 | #13 |
| 13 | #63 | feat(lint-cpp): add the C++ linter | #36 | #14 |
| 14 | #64 | feat(compile-cpp): add the C++ compiler | #37 | #15 |
| 15 | #65 | feat(add-cpp): add codeupipe add for C++ | #38 | #16 |
| 16 | #66 | feat(kotlin): add the Kotlin runtime | #39 | #17 |
| 17 | #67 | feat(lint-kt): add the Kotlin linter | #40 | #18 |
| 18 | #68 | feat(compile-kt): add the Kotlin compiler | #41 | #19 |
| 19 | #69 | feat(add-kt): add codeupipe add for Kotlin | #42 | #20 |
| 20 | #70 | feat(swift): add the Swift runtime | #43 | #21 |
| 21 | #71 | feat(lint-swift): add the Swift linter | #44 | #22 |
| 22 | #72 | feat(compile-swift): add the Swift compiler | #45 | #23 |
| 23 | #73 | feat(add-swift): add codeupipe add for Swift | #46 | #24 |
| 24 | #74 | docs: say what there is now, for each language | #47 | new |

What is different from the first replay:

- #51 is new: the faults of `codeupipe add` in Python, TypeScript, Rust and Go, with 8 new shared cases (55 in all). It was tested alone on `main` in #48, which was closed and not merged.
- The C++, Kotlin and Swift `add` pull requests list their files for the new cases and refuse a name that is only the role. C++ also refuses aliases that would fill the memory.
- #57 also has the compiler fix: compiled Python and TypeScript fail as the live run does when a plain `test` gives a coroutine or a Promise.

`dev` has the same changes (cecad99, by #49 and #50). `dev` and `upstream-preview-3` differ in notices and in the parts of the fork only: CI triggers, ROADMAP.md, tools/parity-gate, the benchmark baselines, and the lists of plain code.

To replay on another commit of `main`: apply the 24 commits of `upstream-preview-3` in order. If `main` moved, solve conflicts in the pull request where they come up.

## Two bundles for the original

1. **Four-language parity** (`upstream/four-language-parity`): #51 to #61 as tested, then #75, the documents for Python, TypeScript, Rust and Go. 12 pull requests.
2. **C++, Kotlin and Swift**: #62 to #74, on `upstream-preview-3`. Send it after the original has the first bundle. Put it on their `main` then. #74 has the document changes of #75 too: keep only what is about the three new languages.
