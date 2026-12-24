// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "codeupipe";

import { lowerClass, snakeCase } from "./lower-class.ts";
import { keyExpression } from "./key-predicate.ts";
import type { KeyTest, LoweredFunction, LoweredStep, Made, StepPlan } from "./step-plan.ts";

/**
 * Writes each step as a plain function.
 *
 * A function has the name `cup_<number>_<class name>`. The number is the
 * place of the step in the run, so two uses of one class have two names. The
 * steps of a nested pipeline are counted in place.
 *
 * Input keys: `steps`.
 * Output keys: `lowered` (a list of LoweredStep).
 */
export class LowerStepsFilter implements Filter {
  call(payload: Payload): Payload {
    const steps = payload.get<StepPlan[]>("steps") ?? [];
    const count = (list: StepPlan[]): number =>
      list.reduce((sum, step) => sum + (step.kind === "pipeline" ? count(step.steps) : 1), 0);
    const width = Math.max(2, String(count(steps)).length);
    let place = 0;
    const gate = (predicate: KeyTest | Made, name: (className: string) => string): LoweredFunction => {
      if (!("key" in predicate)) return lowerClass(predicate, "Predicate", name(predicate.ref.name));
      const called = name("KeyPredicate");
      const code = `function ${called}(data: Map<string, unknown>): boolean {\n    return ${keyExpression(predicate)};\n}`;
      return { name: called, consts: [], code, isAsync: false, names: new Set(), source: undefined };
    };
    const lower = (step: StepPlan): LoweredStep => {
      const { label } = step;
      if (step.kind === "pipeline") return { kind: "pipeline", label, steps: step.steps.map(lower) };
      place += 1;
      const number = String(place).padStart(width, "0");
      const name = (prefix: string, className: string) => `cup_${number}_${prefix}${snakeCase(className)}`;
      if (step.kind === "filter") {
        return { kind: "filter", label, filter: lowerClass(step.filter, "Filter", name("", step.filter.ref.name)) };
      }
      if (step.kind === "tap") {
        return { kind: "tap", label, tap: lowerClass(step.tap, "Tap", name("", step.tap.ref.name)) };
      }
      return {
        kind: "valve",
        label,
        predicate: gate(step.predicate, (className) => name("when_", className)),
        filter: lowerClass(step.filter, "Filter", name("", step.filter.ref.name)),
      };
    };
    return payload.insert("lowered", steps.map(lower));
  }
}
