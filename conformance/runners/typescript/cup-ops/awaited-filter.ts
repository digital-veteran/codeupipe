import type { Filter, Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** A Filter of the vocabulary as an async step ("async": true in a case) */
export class AwaitedFilter implements Filter {
  readonly inner: Filter;

  constructor(inner: Filter) {
    this.inner = inner;
  }

  async call(payload: Payload): Promise<Payload> {
    await new Promise((resolve) => setImmediate(resolve));
    return this.inner.call(payload);
  }
}
