// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import { Hook } from "../../../../packages/codeupipe-ts/src/index.ts";
import type { Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** A Hook of the vocabulary as an async Hook ("hooks": "async" in a case) */
export class AwaitedHook extends Hook {
  readonly inner: Hook;

  constructor(inner: Hook) {
    super();
    this.inner = inner;
  }

  override async before(step: string | null, payload: Payload): Promise<void> {
    await new Promise((resolve) => setImmediate(resolve));
    await this.inner.before(step, payload);
  }

  override async after(step: string | null, payload: Payload): Promise<void> {
    await new Promise((resolve) => setImmediate(resolve));
    await this.inner.after(step, payload);
  }

  override async onError(step: string | null, error: unknown, payload: Payload): Promise<void> {
    await new Promise((resolve) => setImmediate(resolve));
    await this.inner.onError(step, error, payload);
  }
}
