// Modified by Digital Veteran (2026) from orchestrate-solutions/codeupipe.
import type { Payload } from "./payload.ts";
import type { Predicate } from "./predicate.ts";

/**
 * Tap: reads the data as it goes by. It does not write to the Payload.
 * A Tap failure is recorded in State and never stops the run.
 */
export interface Tap<P = Payload> {
  observe(payload: P): void | Promise<void>;
  /** What must be true before `observe`. Each run checks it. */
  readonly requires?: readonly Predicate<P>[];
  /** A Tap does not write, so it has nothing to promise. */
  readonly ensures?: undefined;
}
