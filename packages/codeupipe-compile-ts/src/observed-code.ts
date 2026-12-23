// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import { checkLines } from "./step-contract.ts";
import type { LoweredContract, LoweredStep, PipelineContract } from "./step-plan.ts";

const TYPES = `/** What happened in a run. The State of codeupipe has this shape too. */
export type RunState = {
  /** Step labels, in order. */
  readonly executed: string[];
  /** Steps that a Valve did not run. */
  readonly skipped: string[];
  /** Pairs of label and error. */
  readonly errors: Array<[string, unknown]>;
  /** Label to seconds, when timing is on. */
  readonly timings: Map<string, number>;
  /** The caller's, to follow a run. */
  traceId?: string | null;
};

/**
 * Sees the lifecycle of a run, as a Hook does. \`step\` is the label of the
 * step, or null for the pipeline itself. It reads the data and does not write.
 */
export type RunHook = {
  before?(step: string | null, data: ReadonlyMap<string, unknown>): void | Promise<void>;
  after?(step: string | null, data: ReadonlyMap<string, unknown>): void | Promise<void>;
  onError?(step: string | null, error: unknown, data: ReadonlyMap<string, unknown>): void | Promise<void>;
};

/** An empty State, to give to \`runObserved\` and read after the run. */
export function newState(): RunState {
  return { executed: [], skipped: [], errors: [], timings: new Map() };
}

type cup_Data = Map<string, unknown>;
type cup_Step = {
  label: string;
  tap?: (data: cup_Data) => unknown;
  when?: (data: cup_Data) => boolean;
  run?: (data: cup_Data) => unknown;/*TYPES*/
};

/** Seconds, from the clock that browsers and Node have. */
function cup_now(): number {
  return (globalThis as unknown as { performance: { now(): number } }).performance.now() / 1000;
}`;

const BODY = `  const timed = options.timing ?? TIMING;
  state.executed.length = 0;
  state.skipped.length = 0;
  state.errors.length = 0;
  state.timings.clear();
  state.traceId = options.traceId ?? null;

  let data: cup_Data = new Map(Object.entries(input));
  for (const hook of hooks) await hook.before?.(null, data);
  let failing: string | null = null; // the step that is running when an error escapes
  let started = 0;
  try {
/*REQUIRES*/    for (const { label, tap, when, run/*NAMES*/ } of cup_steps) {
      failing = null;
      if (tap !== undefined) {
        try {
/*BEFORE_TAP*/          await tap(data);
        } catch (error) {
          state.errors.push([label, error]);
        }
        state.executed.push(label);
        continue;
      }
      if (timed) started = cup_now();
      failing = label;
      for (const hook of hooks) await hook.before?.(label, data);
      if (when !== undefined && !when(data)) {
        state.skipped.push(label);
      } else {
/*BEFORE_RUN*/        data = (await run?.(data)) as cup_Data;
/*AFTER_RUN*/        state.executed.push(label);
      }
      for (const hook of hooks) await hook.after?.(label, data);
      if (timed) state.timings.set(label, cup_now() - started);
    }
/*ENSURES*/  } catch (error) {
    if (failing !== null) {
      if (timed) state.timings.set(failing, cup_now() - started);
      for (const hook of hooks) await hook.onError?.(failing, error, data);
    }
    for (const hook of hooks) await hook.onError?.(null, error, data);
    throw error;
  }
  for (const hook of hooks) await hook.after?.(null, data);
  return Object.fromEntries(data);
}`;

/**
 * The code of `runObserved`: a table of the steps, and the loop that the
 * Pipeline has. A nested pipeline is one step, as State and Hooks report it.
 * It runs on a copy of the data, so a Hook that is told of its failure sees
 * the data from before it, as with the pipeline.
 */
// cup: allow-plain a part of EmitModuleFilter
export function observedCode(steps: LoweredStep[], linesOf: (steps: LoweredStep[]) => string[], hooks: string[], timing: boolean,
                             own: PipelineContract<LoweredContract>): string {
  const nested: string[] = [];
  let checked = false;
  const rows = steps.map((step) => {
    const label = `label: ${JSON.stringify(step.label)}`;
    // The checks of a step are a part of its row. Those of a nested pipeline are in its function.
    const checks = step.kind === "pipeline" ? "" : (["requires", "ensures"] as const).map((side) => {
      const lines = checkLines(step.contract[side], step.label, side, "      ");
      if (lines.length > 0) checked = true;
      return lines.length === 0 ? "" : `,\n    ${side}: (data) => {\n${lines.join("\n")}\n    }`;
    }).join("");
    if (step.kind === "tap") return `  { ${label}, tap: ${step.tap.name}${checks} },`;
    if (step.kind === "valve") return `  { ${label}, when: ${step.predicate.name}, run: ${step.filter.name}${checks} },`;
    if (step.kind === "filter") return `  { ${label}, run: ${step.filter.name}${checks} },`;
    const name = `cup_nested_${nested.length + 1}`;
    nested.push([`/** The steps of ${step.label}. */`, `async function ${name}(outer: cup_Data): Promise<cup_Data> {`,
      "  const data = new Map(outer);", ...linesOf([step]), "  return data;", "}"].join("\n"));
    return `  { ${label}, run: ${name} },`;
  });

  const hasHooks = hooks.length > 0;
  const options = `/** What \`runObserved\` takes besides the input. */
export type RunOptions = {
  /** Written by the run, which empties it first. */
  state?: RunState;
  hooks${hasHooks ? "" : "?"}: readonly RunHook[];
  /** Whether the time of each step goes in the State. The default is ${timing}, as in the pipeline. */
  timing?: boolean;
  traceId?: string;
};`;
  const sourceHooks = `/** The Hooks of the pipeline. Give \`runObserved\` a RunHook for what each one does. */
export const SOURCE_HOOKS: readonly string[] = ${JSON.stringify(hooks)};`;
  const check = `  if (options?.hooks === undefined) {
    throw new TypeError("The pipeline has Hooks (" + SOURCE_HOOKS.join(", ") + "). Give runObserved hooks, or hooks: [] to run without them.");
  }
`;
  const head = `/** Runs the steps in order on a copy of \`input\`, with State and Hooks, and returns the result. */
export async function runObserved(input: Record<string, unknown>, options: RunOptions${hasHooks ? "" : " = {}"}): Promise<Record<string, unknown>> {
${hasHooks ? check : ""}  const state = options.state ?? newState();
  const hooks = options.hooks${hasHooks ? "" : " ?? []"};
`;
  // Only a pipeline that has a step contract gets the code of the checks.
  const requires = checkLines(own.contract.requires, own.owner, "requires", "    ");
  const ensures = checkLines(own.contract.ensures, own.owner, "ensures", "    ");
  const parts: Record<string, string> = {
    TYPES: checked ? "\n  requires?: (data: cup_Data) => void;\n  ensures?: (data: cup_Data) => void;" : "",
    NAMES: checked ? ", requires, ensures" : "",
    BEFORE_TAP: checked ? "          requires?.(data);\n" : "",
    BEFORE_RUN: checked ? "        requires?.(data);\n" : "",
    AFTER_RUN: checked ? "        ensures?.(data);\n" : "",
    REQUIRES: requires.map((line) => line + "\n").join(""),
    ENSURES: ensures.length === 0 ? "" : ["    failing = null; // what is left to fail is the pipeline itself", ...ensures].join("\n") + "\n",
  };
  const fill = (text: string) => text.replace(/\/\*([A-Z_]+)\*\//g, (_, part: string) => parts[part] ?? "");
  return [fill(TYPES), options, ...(hasHooks ? [sourceHooks] : []), ...nested,
    `const cup_steps: cup_Step[] = [${rows.length > 0 ? "\n" + rows.join("\n") + "\n" : ""}];`,
    head + fill(BODY.replace("TIMING", String(timing)))].join("\n\n");
}
