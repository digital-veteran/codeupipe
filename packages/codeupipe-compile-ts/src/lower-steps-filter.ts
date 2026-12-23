// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "codeupipe";

import { contractOf, lowerClass, snakeCase } from "./lower-class.ts";
import { keyExpression } from "./step-contract.ts";
import type {
  ConditionPlan, ContractPlan, KeyTest, LoweredCondition, LoweredContract, LoweredFunction, LoweredStep, Made, PipelineContract, StepPlan,
} from "./step-plan.ts";

/**
 * Writes each step as a plain function.
 *
 * A function has the name `cup_<number>_<class name>`. The number is the
 * place of the step in the run, so two uses of one class have two names. The
 * steps of a nested pipeline are counted in place.
 *
 * The conditions of a step contract are lowered too: a KeyPredicate to an
 * expression, and a Predicate of the project to a function.
 *
 * Input keys: `steps`, `contract`.
 * Output keys: `lowered` (a list of LoweredStep), `contract` (lowered).
 */
export class LowerStepsFilter implements Filter {
  call(payload: Payload): Payload {
    const steps = payload.get<StepPlan[]>("steps") ?? [];
    const count = (list: StepPlan[]): number =>
      list.reduce((sum, step) => sum + (step.kind === "pipeline" ? count(step.steps) : 1), 0);
    const width = Math.max(2, String(count(steps)).length);
    let place = 0;
    let pipelines = 0;
    const conditions = (list: ConditionPlan[], prefix: string): LoweredCondition[] => list.map(({ name, test }, index) => {
      if ("key" in test) return { name, test: keyExpression(test), code: undefined };
      const code = lowerClass(test, "Predicate", `${prefix}_${index + 1}_${snakeCase(test.ref.name)}`);
      return { name, test: `${code.name}(data)`, code };
    });
    const contract = (plan: ContractPlan, prefix: string): LoweredContract => ({
      requires: conditions(plan.requires, `${prefix}_requires`), ensures: conditions(plan.ensures, `${prefix}_ensures`),
    });
    const own = (plan: PipelineContract<ContractPlan>): PipelineContract<LoweredContract> => {
      pipelines += 1;
      return { owner: plan.owner, contract: contract(plan.contract, `cup_pipeline_${pipelines}`) };
    };
    const gate = (predicate: KeyTest | Made, name: (className: string) => string): LoweredFunction => {
      if (!("key" in predicate)) return lowerClass(predicate, "Predicate", name(predicate.ref.name));
      const called = name("KeyPredicate");
      const code = `function ${called}(data: Map<string, unknown>): boolean {\n    return ${keyExpression(predicate)};\n}`;
      return { name: called, consts: [], code, isAsync: false, names: new Set(), source: undefined };
    };
    const lower = (step: StepPlan): LoweredStep => {
      const { label } = step;
      if (step.kind === "pipeline") return { kind: "pipeline", label, contract: own(step.contract), steps: step.steps.map(lower) };
      place += 1;
      const number = String(place).padStart(width, "0");
      const name = (prefix: string, className: string) => `cup_${number}_${prefix}${snakeCase(className)}`;
      if (step.kind === "filter") {
        return {
          kind: "filter", label, filter: lowerClass(step.filter, "Filter", name("", step.filter.ref.name)),
          contract: contract(contractOf(step.filter, "Filter"), `cup_${number}`),
        };
      }
      if (step.kind === "tap") {
        return {
          kind: "tap", label, tap: lowerClass(step.tap, "Tap", name("", step.tap.ref.name)),
          contract: contract(contractOf(step.tap, "Tap"), `cup_${number}`),
        };
      }
      return {
        kind: "valve",
        label,
        predicate: gate(step.predicate, (className) => name("when_", className)),
        filter: lowerClass(step.filter, "Filter", name("", step.filter.ref.name)),
        contract: contract(contractOf(step.filter, "Filter"), `cup_${number}`),
      };
    };
    const outer = payload.get<PipelineContract<ContractPlan>>("contract") ?? { owner: "", contract: { requires: [], ensures: [] } };
    return payload.insert("contract", own(outer)).insert("lowered", steps.map(lower));
  }
}
