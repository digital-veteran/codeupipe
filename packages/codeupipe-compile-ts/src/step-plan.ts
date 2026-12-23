// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import type ts from "typescript";

import type { ClassRef, Source } from "./source-files.ts";

/** A step class, with the arguments that the pipeline gives to its constructor. */
export type Made = { ref: ClassRef; args: readonly ts.Expression[]; argSource: Source };

/** One step of the pipeline, in the order of the run. `label` is the name that State and Hooks report. */
export type StepPlan =
  | { kind: "filter"; label: string; filter: Made }
  | { kind: "valve"; label: string; predicate: Made; filter: Made }
  | { kind: "tap"; label: string; tap: Made }
  | { kind: "pipeline"; label: string; steps: StepPlan[] };

/** One step as plain code. */
export type LoweredFunction = {
  /** The name of the function. */
  name: string;
  /** The constants that hold the settings of the instance. */
  consts: string[];
  /** The function. */
  code: string;
  /** Whether a call of it is awaited. */
  isAsync: boolean;
  /** The identifiers that the constants and the function use. */
  names: Set<string>;
  /** The file that the class is in. */
  source: Source;
};

export type LoweredStep =
  | { kind: "filter"; label: string; filter: LoweredFunction }
  | { kind: "valve"; label: string; predicate: LoweredFunction; filter: LoweredFunction }
  | { kind: "tap"; label: string; tap: LoweredFunction }
  | { kind: "pipeline"; label: string; steps: LoweredStep[] };
