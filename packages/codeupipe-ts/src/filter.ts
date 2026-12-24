// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import type { Payload } from "./payload.ts";
import type { Predicate } from "./predicate.ts";

/** Filter: changes the data. A failure throws. `call` can be async. */
export interface Filter<P = Payload> {
  call(payload: P): P | Promise<P>;
}
