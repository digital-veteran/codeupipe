// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// The compiled `runObserved` gives the output, the State and the Hook events of the pipeline.
import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

import ts from "typescript";

import { Payload, State } from "../../codeupipe-ts/src/index.ts";
import type { Hook, Pipeline } from "../../codeupipe-ts/src/index.ts";
import { compile } from "../src/index.ts";
import { project } from "./compile-in.ts";

const CORE = pathToFileURL(join(import.meta.dirname, "../../codeupipe-ts/src/index.ts")).href;

type Reader = { get(key: string): unknown };
type Observed = {
  run?: (input: Record<string, unknown>) => Promise<Record<string, unknown>>;
  runObserved(input: Record<string, unknown>, options?: Record<string, unknown>): Promise<Record<string, unknown>>;
  newState(): State & { traceId?: string | null };
  SOURCE_HOOKS?: string[];
};

const STEPS = {
  "add-filter.ts": `export class AddFilter {
  by: number;
  constructor(by = 1) { this.by = by; }
  call(payload) { return payload.insert("n", payload.get("n", 0) + this.by); }
}
`,
  "later-filter.ts": `export class LaterFilter { async call(payload) { await Promise.resolve(); return payload.insert("later", true); } }\n`,
  "check-filter.ts": `export class CheckFilter {
  call(payload) { payload.insert("n", -1); if (payload.has("bad")) throw new RangeError("bad input"); return payload; }
}
`,
  "is-on-predicate.ts": `export class IsOnPredicate {
  test(payload) { if (payload.get("on") === "throw") throw new Error("no answer"); return payload.get("on") === true; }
}
`,
  "fail-tap.ts": `export class FailTap { observe(payload) { throw new Error("sink is down"); } }\n`,
  "reject-tap.ts": `export class RejectTap { observe(payload) { return Promise.reject(new Error("sink is late")); } }\n`,
};
const IMPORTS = `import { Pipeline } from ${JSON.stringify(CORE)};
import { AddFilter } from "./add-filter.ts";
import { CheckFilter } from "./check-filter.ts";
import { FailTap } from "./fail-tap.ts";
import { IsOnPredicate } from "./is-on-predicate.ts";
import { LaterFilter } from "./later-filter.ts";
import { RejectTap } from "./reject-tap.ts";
`;
const MAIN = `${IMPORTS}
class DeepPipeline extends Pipeline {
  constructor() { super(); this.addFilter(new AddFilter(1000)); this.addFilter(new CheckFilter()); }
}
class InnerPipeline extends Pipeline {
  constructor() { super(); this.addFilter(new AddFilter(10)); this.addTap(new FailTap()); this.addPipeline(new DeepPipeline()); }
}
class EmptyPipeline extends Pipeline {}
export class MainPipeline extends Pipeline {
  constructor() {
    super();
    this.addFilter(new AddFilter());
    this.addValve(new IsOnPredicate(), new AddFilter(100));
    this.addTap(new FailTap());
    this.addTap(new RejectTap());
    this.addPipeline(new InnerPipeline());
    this.addPipeline(new EmptyPipeline());
    this.addFilter(new LaterFilter());
    this.addTap(new FailTap());
  }
}
`;

async function load(main: string): Promise<{ live: () => Pipeline; compiled: Observed; outFile: string }> {
  const root = project({ ...STEPS, "pipeline.ts": main });
  const outFile = join(root, "compiled.ts");
  await compile(join(root, "pipeline.ts"), "MainPipeline", { outFile });
  const { MainPipeline } = await import(pathToFileURL(join(root, "pipeline.ts")).href);
  return { live: () => new MainPipeline(), compiled: await import(pathToFileURL(outFile).href), outFile };
}

/** Writes each event, with the value of `n` at that time. It throws at the event `failAt`. */
function recorder(events: string[], failAt = "") {
  const write = async (event: string, data: Reader) => {
    events.push(`${event} n=${String(data.get("n") ?? null)}`);
    await Promise.resolve();
    if (event === failAt) throw new Error(`the Hook failed at ${event}`);
  };
  return {
    before: (step: string | null, data: Reader) => write(`before ${step}`, data),
    after: (step: string | null, data: Reader) => write(`after ${step}`, data),
    onError: (step: string | null, error: unknown, data: Reader) => write(`error ${step} ${String(error)}`, data),
  };
}

const outcome = (run: Promise<unknown>) => run.then((output) => ({ output }), (error: unknown) => ({ error: String(error) }));
const report = (state: State) => ({
  executed: state.executed, skipped: state.skipped, errors: state.errors.map(([label, error]) => [label, String(error)]),
  timed: [...state.timings.keys()],
});

test("runObserved gives the output, State and Hook events of the pipeline", async () => {
  const { live, compiled } = await load(MAIN);
  for (const input of [{}, { on: true }, { on: "throw" }, { n: 5, bad: 1 }]) {
    for (const failAt of ["", "before null", "before AddFilter#2", "after InnerPipeline", "after null"]) {
      const [expected, got]: [string[], string[]] = [[], []];
      const pipeline = live();
      pipeline.useHook(recorder(expected, failAt) as unknown as Hook);
      pipeline.observe();
      const wanted = await outcome(pipeline.run(new Payload(structuredClone(input))).then((out) => out.toDict()));
      const state = compiled.newState();
      const given = structuredClone(input);
      assert.deepEqual(await outcome(compiled.runObserved(given, { state, hooks: [recorder(got, failAt)], timing: true })), wanted);
      assert.deepEqual(given, input);
      assert.deepEqual(got, expected);
      assert.deepEqual(report(state), report(pipeline.state));
      if (failAt === "") assert.deepEqual(await outcome(compiled.run!(given)), wanted); // the fast run too
    }
  }
});

test("a State is emptied by the next run, can be the State of codeupipe, and has the trace id", async () => {
  const { compiled } = await load(MAIN);
  const state: State & { traceId?: string | null } = new State();
  await compiled.runObserved({}, { state, timing: true, traceId: "req-42" });
  const first = report(state);
  assert.equal(state.traceId, "req-42");
  assert.ok([...state.timings.values()].every((seconds) => seconds >= 0));
  await compiled.runObserved({}, { state });
  assert.deepEqual(report(state), { ...first, timed: [] });
  assert.equal(state.traceId, null);
});

test("a pipeline with Hooks has no run, and its Hooks are not lost unseen", async () => {
  const { compiled } = await load(`${IMPORTS}
class AuditHook {}
export class MainPipeline extends Pipeline {
  constructor() { super(); this.useHook(new AuditHook()); this.addFilter(new AddFilter()); }
}
`);
  assert.equal(compiled.run, undefined);
  assert.deepEqual(compiled.SOURCE_HOOKS, ["AuditHook"]);
  await assert.rejects(compiled.runObserved({}), /The pipeline has Hooks \(AuditHook\)/);
  assert.deepEqual(await compiled.runObserved({}, { hooks: [] }), { n: 1 });
});

test("a pipeline that turns timing on has timings by default", async () => {
  const { compiled } = await load(`${IMPORTS}
export class MainPipeline extends Pipeline {
  constructor() { super(); this.observe({ timing: true, lineage: false }); this.addFilter(new AddFilter()); }
}
`);
  const state = compiled.newState();
  await compiled.runObserved({}, { state });
  assert.deepEqual([...state.timings.keys()], ["AddFilter"]);
  await compiled.runObserved({}, { state, timing: false });
  assert.equal(state.timings.size, 0);
});

test("the observed code of nested pipelines and Hooks passes a strict type check", async () => {
  const typed = (name: string, body: string) => `import type { Payload } from "codeupipe";\nexport class ${name} { ${body} }\n`;
  const root = project({
    "add-filter.ts": typed("AddFilter", `call(payload: Payload): Payload { return payload.insert("n", payload.get("n", 0) + 1); }`),
    "seen-tap.ts": typed("SeenTap", `observe(payload: Payload): void { payload.get("n"); }`),
    "pipeline.ts": `import { Pipeline } from "codeupipe";
import { AddFilter } from "./add-filter.ts";
import { SeenTap } from "./seen-tap.ts";
class InnerPipeline extends Pipeline { constructor() { super(); this.addFilter(new AddFilter()); this.addTap(new SeenTap()); } }
export class MainPipeline extends Pipeline { constructor() { super(); this.useHook(new AnyHook()); this.addPipeline(new InnerPipeline()); } }
`,
  });
  const outFile = join(root, "compiled.ts");
  await compile(join(root, "pipeline.ts"), "MainPipeline", { outFile });
  const program = ts.createProgram([outFile], {
    strict: true, noEmit: true, noUncheckedIndexedAccess: true, exactOptionalPropertyTypes: true, target: ts.ScriptTarget.ES2022,
    module: ts.ModuleKind.NodeNext, moduleResolution: ts.ModuleResolutionKind.NodeNext, lib: ["lib.es2022.d.ts"], types: [],
  });
  assert.deepEqual(ts.getPreEmitDiagnostics(program).map((d) => ts.flattenDiagnosticMessageText(d.messageText, " ")), []);
});
