// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Payload, Predicate } from "../../../../packages/codeupipe-ts/src/index.ts";

/** A valve predicate that throws. */
export class FailPredicate implements Predicate {
  readonly message: string;

  constructor(message: string) {
    this.message = message;
  }

  test(_payload: Payload): boolean {
    throw new Error(this.message);
  }
}
