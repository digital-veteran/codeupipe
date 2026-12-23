// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
/**
 * A step was given data that it does not accept, or broke its promise.
 *
 * `step` is the label of the step, `side` is "requires" or "ensures", and
 * `condition` names the Predicate that was false. The value is not in the
 * error: it goes to logs, and the data can be private.
 */
export class StepContractError extends Error {
  readonly step: string;
  readonly side: "requires" | "ensures";
  readonly condition: string;

  constructor(step: string, side: "requires" | "ensures", condition: string) {
    super(`${step} ${side} ${condition}`);
    this.name = "StepContractError";
    this.step = step;
    this.side = side;
    this.condition = condition;
  }
}
