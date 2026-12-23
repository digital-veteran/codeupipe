// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
// Compiled code checks step contracts as the live run does. The shared rules
// are in conformance/cases/contract.json; these are the shapes that a case
// cannot say. Each pipeline here is run live and compiled, and compared.
import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { pathToFileURL } from "node:url";

import ts from "typescript";

import { compile } from "../src/index.ts";

// In this package, so that the live run finds codeupipe, and Node removes the types.
const ROOT = mkdtempSync(join(import.meta.dirname, "tmp-contracts-"));
test.after(async () => (await import("node:fs")).rmSync(ROOT, { recursive: true, force: true }));

const STEPS = `import { KeyPredicate } from "codeupipe";
import type { Filter, Payload, Predicate, Tap } from "codeupipe";
import { LIMIT } from "./limit.ts";

export class BelowPredicate implements Predicate {
  readonly key: string;
  readonly most: number;
  constructor(key: string, most: number) { this.key = key; this.most = most; }
  test(payload: Payload): boolean {
    const value = payload.get(this.key, 0);
    if (value === null) throw new Error("no number");
    return value < this.most + LIMIT;
  }
}

/** A key from the constructor, a type that can be left out, and a setting that is read again. */
export class KeyedFilter implements Filter {
  readonly key: string;
  readonly requires;
  readonly ensures;
  constructor(key: string, type?: "number" | "string", most = 5) {
    this.key = key;
    this.requires = [new KeyPredicate(key, type), new BelowPredicate(this.key, most), new BelowPredicate("b", 1)];
    this.ensures = [new KeyPredicate("done", "bool")] as const;
  }
  call(payload: Payload): Payload {
    if (payload.get("skip") !== null) return payload;
    return payload.insert("done", payload.get(this.key) !== "no");
  }
}

export class SlowFilter implements Filter {
  requires: Predicate[] = [new KeyPredicate("a")];
  ensures = [new KeyPredicate("a", "map")];
  static readonly requires = "not a step contract";
  async call(payload: Payload): Promise<Payload> { await null; return payload.insert("slow", 1); }
}

export class PlainFilter implements Filter {
  readonly requires = [];
  ensures?: Predicate[];
  call(payload: Payload): Payload { return payload.insert("plain", 1); }
}

export class ReadTap implements Tap {
  readonly requires = ([new KeyPredicate("a", "number")] satisfies Predicate[]);
  observe(payload: Payload): void { if (payload.get("a") === 2) throw new Error("tap"); }
}
`;
const HEAD = `import { KeyPredicate, Pipeline } from "codeupipe";
import { BelowPredicate, KeyedFilter, PlainFilter, ReadTap, SlowFilter } from "./steps.ts";
`;
writeFileSync(join(ROOT, "limit.ts"), "export const LIMIT = 0;\n");
writeFileSync(join(ROOT, "steps.ts"), STEPS);

type Data = Record<string, unknown>;
const INPUTS: Data[] = [{}, { a: 1 }, { a: 1, b: 0 }, { a: 2, b: 3 }, { a: null }, { a: "no", b: 0 }, { a: {}, b: 0, c: 1 }, { a: 9 },
  { a: 1, skip: 1 }, { a: [], c: "x" }, { a: true, b: 0, c: null }, { b: null, a: 1 }, { a: 1, b: 0, c: 1, d: 1 }];

let count = 0;
async function compiled(source: string): Promise<{ code: string; live: any; made: any; files: string[] }> {
  count += 1;
  const file = join(ROOT, `case-${count}-pipeline.ts`);
  const outFile = join(ROOT, `case-${count}-compiled.ts`);
  writeFileSync(file, HEAD + source);
  const code = await compile(file, "OuterPipeline", { outFile });
  return { code, live: await import(pathToFileURL(file).href), made: await import(pathToFileURL(outFile).href), files: [file, outFile] };
}

class SeenHook {
  readonly seen: unknown[] = [];
  #note(what: string, step: string | null, data: any): void {
    this.seen.push([what, step, typeof data.toDict === "function" ? data.toDict() : Object.fromEntries(data)]);
  }
  before(step: string | null, data: unknown): void { this.#note("before", step, data); }
  after(step: string | null, data: unknown): void { this.#note("after", step, data); }
  onError(step: string | null, error: unknown, data: unknown): void { this.#note(`error ${String(error)}`, step, data); }
}

const outcome = async (run: () => Promise<unknown>): Promise<unknown> => {
  try { return await run(); } catch (error) { return `failed: ${String(error)}`; }
};

/** The output or the error of `run`, and with `runObserved` the State and the Hooks too, are those of the live run. */
async function assertSame(source: string): Promise<{ code: string; files: string[]; failed: number }> {
  const { code, live, made, files } = await compiled(source);
  const { Payload } = await import("codeupipe");
  let failed = 0;
  for (const input of INPUTS) {
    const pipeline = new live.OuterPipeline();
    const hook = new SeenHook();
    pipeline.useHook(hook);
    const want = await outcome(async () => (await pipeline.run(new Payload(input))).toDict());
    if (typeof want === "string") failed += 1;
    const about = `${JSON.stringify(input)}\n${source}`;
    assert.deepEqual(await outcome(() => made.run(input)), want, about);

    const state = made.newState();
    const other = new SeenHook();
    assert.deepEqual(await outcome(() => made.runObserved(input, { state, hooks: [other] })), want, about);
    assert.deepEqual(other.seen, hook.seen, about);
    assert.deepEqual([state.executed, state.skipped, state.errors.map(String)],
      [pipeline.state.executed, pipeline.state.skipped, pipeline.state.errors.map(String)], about);
  }
  return { code, files, failed };
}

const ALL = `export class DeepPipeline extends Pipeline {
  override readonly requires = [new KeyPredicate("c")];
  constructor() { super(); this.addFilter(new PlainFilter()); }
}
export class EmptyPipeline extends Pipeline {
  override readonly ensures = [new BelowPredicate("b", 2)];
}
export class InnerPipeline extends Pipeline {
  constructor() {
    super();
    this.addPipeline(new DeepPipeline());
    this.ensures = [new KeyPredicate("d")];
    this.addTap(new ReadTap());
  }
}
export class OuterPipeline extends Pipeline {
  override requires = [new KeyPredicate("a"), new BelowPredicate("b", 4)];
  constructor() {
    super();
    this.addValve(new KeyPredicate("b", "number"), new KeyedFilter("a", "number"));
    this.addTap(new ReadTap());
    this.addPipeline(new EmptyPipeline());
    this.addPipeline(new InnerPipeline());
    this.addFilter(new KeyedFilter("a"));
    this.ensures = [new KeyPredicate("plain")];
  }
}
`;

test("steps, Valves, Taps and pipelines in pipelines give the same as the live run", async () => {
  await assertSame(ALL);
});

/** A pipeline of random steps and random conditions. */
function randomSource(seed: number): string {
  let state = seed * 7919 + 1;
  const next = (below: number) => { state = (state * 48271) % 2147483647; return state % below; };
  const pick = <T>(list: readonly T[]): T => list[next(list.length)] as T;
  const condition = () => pick([`new KeyPredicate("${pick(["a", "b", "c"])}")`, `new KeyPredicate("a", "${pick(["number", "null", "map", "list", "bool", "string"])}")`,
    `new BelowPredicate("b", ${next(4)})`]);
  const list = () => `[${Array.from({ length: next(3) }, condition).join(", ")}]`;
  const classes: string[] = [];
  const pipeline = (name: string, depth: number): void => {
    const filter = () => pick(['new KeyedFilter("a")', 'new KeyedFilter("a", "number", 3)', "new SlowFilter()", "new PlainFilter()", "new PlainFilter()"]);
    const lines = Array.from({ length: 1 + next(3) }, () => {
      const kind = next(depth > 0 ? 4 : 3);
      if (kind === 0) return `this.addFilter(${filter()});`;
      if (kind === 1) return `this.addValve(${condition()}, ${filter()});`;
      if (kind === 2) return "this.addTap(new ReadTap());";
      const inner = `Inner${classes.length}${depth}${next(1000)}Pipeline`;
      pipeline(inner, depth - 1);
      return `this.addPipeline(new ${inner}());`;
    });
    const own = next(2) === 0 ? "" : `  override requires = ${list()};\n  override ensures = ${list()};\n`;
    classes.push(`export class ${name} extends Pipeline {\n${own}  constructor() {\n    super();\n    ${lines.join("\n    ")}\n  }\n}\n`);
  };
  pipeline("OuterPipeline", 2);
  return classes.join("");
}

test("60 random pipelines give the same as the live run", async () => {
  let failed = 0;
  for (let seed = 1; seed <= 60; seed += 1) failed += (await assertSame(randomSource(seed))).failed;
  const runs = 60 * INPUTS.length;
  assert.ok(failed > runs / 10 && failed < runs * 0.95, `${failed} of ${runs} runs failed, so the test says little`);
});

test("the module type-checks, and has its own error and no import of codeupipe", async () => {
  const { code, files } = await assertSame(ALL);
  assert.doesNotMatch(code, /from "codeupipe/);
  const program = ts.createProgram(files, {
    strict: true, noEmit: true, target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.NodeNext, moduleResolution: ts.ModuleResolutionKind.NodeNext,
    allowImportingTsExtensions: true, noUncheckedIndexedAccess: true, noImplicitOverride: true, erasableSyntaxOnly: true, verbatimModuleSyntax: true,
    skipLibCheck: true, types: [],
  });
  assert.deepEqual(ts.getPreEmitDiagnostics(program).map((each) => ts.flattenDiagnosticMessageText(each.messageText, " ")), []);
  const made = await import(pathToFileURL(files[1] ?? "").href);
  const error = await made.run({}).catch((each: unknown) => each);
  assert.ok(error instanceof made.StepContractError);
  assert.deepEqual([error.name, error.step, error.side, error.condition], ["StepContractError", "OuterPipeline", "requires", "KeyPredicate(a)"]);
});

test("a pipeline with no step contract has no code for one", async () => {
  const { code } = await compiled(`export class OuterPipeline extends Pipeline {
  constructor() { super(); this.addFilter(new PlainFilter()); this.addValve(new KeyPredicate("a"), new PlainFilter()); }
}
`);
  assert.doesNotMatch(code, /StepContract|requires|ensures|\/\*[A-Z_]+\*\//);
});

const refused: Array<[string, string, RegExp]> = [
  ["a list from another place", "readonly requires = SHARED;", /requires is not a list that is written there \(`SHARED`\)/],
  ["a list with a spread", "readonly requires = [...SHARED];", /a condition of requires is not `new ClassName\(\.\.\.\)`/],
  ["a condition that is not made there", "readonly ensures = [ONE];", /a condition of ensures is not `new ClassName/],
  ["a getter", "get requires() { return [new KeyPredicate(\"a\")]; }", /requires is not a property/],
  ["an argument that is not a literal", "readonly requires = [new KeyPredicate(NAME)];", /an argument that is not a literal \(`NAME`\)/],
  ["a type that does not exist", "readonly requires = [new KeyPredicate(\"a\", \"int\")];", /KeyPredicate has no type `"int"`/],
  ["a condition with an async test", "readonly requires = [new LatePredicate()];", /test is async/],
];
for (const [name, line, message] of refused) {
  test(`refused, and not dropped: ${name}`, async () => {
    const classes = (step: string, own: string) => `const SHARED: any[] = []; const ONE: any = null; const NAME = "a";
class LatePredicate { async test(payload) { return payload.has("a"); } }
class OneFilter { ${step} call(payload) { return payload; } }
export class OuterPipeline extends Pipeline { ${own} constructor() { super(); this.addFilter(new OneFilter()); } }
`;
    await assert.rejects(compiled(classes(line, "")), { name: "CompileRefusal", message });
    await assert.rejects(compiled(classes("", line)), { name: "CompileRefusal", message });
  });
}

test("a Tap with ensures is refused", async () => {
  await assert.rejects(compiled(`class OneTap { ensures = [new KeyPredicate("a")]; observe(payload) {} }
export class OuterPipeline extends Pipeline { constructor() { super(); this.addTap(new OneTap()); } }
`), /a Tap has no ensures/);
});
