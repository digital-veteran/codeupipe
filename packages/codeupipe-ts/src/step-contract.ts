// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import { KeyPredicate } from "./key-predicate.ts";
import type { Predicate } from "./predicate.ts";
import { StepContractError } from "./step-contract-error.ts";
import { labelOf } from "./step-label.ts";

type Side = "requires" | "ensures";
type Condition<P> = { name: string; predicate: Predicate<P> };

/** The two sides of one step contract. The first false condition stops the check. */
export class StepContract<P> { // cup: allow-plain the framework itself: a primitive is made of this
  readonly #sides: Record<Side, Condition<P>[]>;

  constructor(requires: Condition<P>[], ensures: Condition<P>[]) {
    this.#sides = { requires, ensures };
  }

  check(side: Side, label: string, payload: P): void {
    for (const { name, predicate } of this.#sides[side]) {
      const answer: unknown = predicate.test(payload);
      // A promise is never false, so a check of it would always pass.
      if (typeof (answer as { then?: unknown } | null | undefined)?.then === "function") {
        throw new TypeError(`${label} ${side} ${name}, whose test is async. A step contract takes sync Predicates.`);
      }
      if (!answer) throw new StepContractError(label, side, name);
    }
  }
}

/** One side: the name of each condition, and its Predicate. */
function conditionsOf<P>(owner: object, side: Side): Condition<P>[] { // cup: allow-plain the framework itself: a primitive is made of this
  const given = (owner as Record<Side, unknown>)[side];
  if (given === undefined) return [];
  const who = `${labelOf(owner)}.${side}`;
  if (!Array.isArray(given)) throw new TypeError(`${who} is a list of Predicates. The value that was given is not one.`);
  const uses = new Map<string, number>();
  return given.map((condition: unknown) => {
    const test = typeof condition === "object" ? (condition as { test?: unknown } | null)?.test : undefined;
    if (typeof test !== "function") {
      const what = typeof condition === "function" ? "a function" : condition === null || condition === undefined
        ? String(condition) : `a ${labelOf(condition)}`;
      throw new TypeError(`${who} takes Predicates, objects with test(payload). The value that was given (${what}) is not one.`);
    }
    if (Object.prototype.toString.call(test) === "[object AsyncFunction]") {
      throw new TypeError(`${who} takes sync Predicates. The test of ${labelOf(condition)} is async.`);
    }
    const predicate = condition as Predicate<P>;
    if (condition instanceof KeyPredicate) return { name: String(condition), predicate };
    const base = labelOf(condition);
    const count = (uses.get(base) ?? 0) + 1;
    uses.set(base, count);
    return { name: count === 1 ? base : `${base}#${count}`, predicate };
  });
}

/**
 * The step contract of a step, or undefined when it has none. A list with
 * something that is not a sync Predicate is refused with a TypeError.
 */
export function readContract<P>(owner: object): StepContract<P> | undefined {
  const requires = conditionsOf<P>(owner, "requires");
  const ensures = conditionsOf<P>(owner, "ensures");
  return requires.length + ensures.length > 0 ? new StepContract(requires, ensures) : undefined;
}
