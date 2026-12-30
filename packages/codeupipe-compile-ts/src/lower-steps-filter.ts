import type { Filter, Payload } from "codeupipe";

import { lowerClass, snakeCase } from "./lower-class.ts";
import { keyExpression } from "./key-predicate.ts";
import type { KeyTest, LoweredFunction, LoweredStep, Made, StepPlan } from "./step-plan.ts";

/**
 * Writes each step as a plain function.
 *
 * A function has the name `cup_<number>_<class name>`. The number is the
 * place of the step in the run, so two uses of one class have two names.
 *
 * Input keys: `steps`.
 * Output keys: `lowered` (a list of LoweredStep).
 */
export class LowerStepsFilter implements Filter {
  call(payload: Payload): Payload {
    const steps = payload.get<StepPlan[]>("steps") ?? [];
    const width = Math.max(2, String(steps.length).length);
    const gate = (predicate: KeyTest | Made, name: (className: string) => string): LoweredFunction => {
      if (!("key" in predicate)) return lowerClass(predicate, "Predicate", name(predicate.ref.name));
      const called = name("KeyPredicate");
      const code = `function ${called}(data: Map<string, unknown>): boolean {\n    return ${keyExpression(predicate)};\n}`;
      return { name: called, consts: [], code, isAsync: false, names: new Set(), source: undefined };
    };
    const lowered: LoweredStep[] = steps.map((step, index) => {
      const number = String(index + 1).padStart(width, "0");
      const name = (prefix: string, className: string) => `cup_${number}_${prefix}${snakeCase(className)}`;
      if (step.kind === "filter") {
        return { kind: "filter", filter: lowerClass(step.filter, "Filter", name("", step.filter.ref.name)) };
      }
      if (step.kind === "tap") {
        return { kind: "tap", tap: lowerClass(step.tap, "Tap", name("", step.tap.ref.name)) };
      }
      return {
        kind: "valve",
        predicate: gate(step.predicate, (className) => name("when_", className)),
        filter: lowerClass(step.filter, "Filter", name("", step.filter.ref.name)),
      };
    });
    return payload.insert("lowered", lowered);
  }
}
