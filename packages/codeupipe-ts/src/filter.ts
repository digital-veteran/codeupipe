// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import type { Payload } from "./payload.ts";
import type { Predicate } from "./predicate.ts";

/** Filter: changes the data. A failure throws. `call` can be async. */
export interface Filter<P = Payload> {
  call(payload: P): P | Promise<P>;
  /** What must be true before `call`. Each run checks it. */
  readonly requires?: readonly Predicate<P>[];
  /** What `call` promises. Each run checks it. */
  readonly ensures?: readonly Predicate<P>[];
}
