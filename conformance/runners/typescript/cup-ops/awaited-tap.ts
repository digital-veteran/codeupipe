import type { Payload, Tap } from "../../../../packages/codeupipe-ts/src/index.ts";

/** A Tap of the vocabulary as an async step ("async": true in a case) */
export class AwaitedTap implements Tap {
  readonly inner: Tap;

  constructor(inner: Tap) {
    this.inner = inner;
  }

  async observe(payload: Payload): Promise<void> {
    await new Promise((resolve) => setImmediate(resolve));
    await this.inner.observe(payload);
  }
}
