// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** insert key = value, as an async step ("async": true in a case) */
export class AsyncSetFilter implements Filter {
  readonly key: string;
  readonly value: unknown;

  constructor(key: string, value: unknown) {
    this.key = key;
    this.value = value;
  }

  async call(payload: Payload): Promise<Payload> {
    await new Promise((resolve) => setTimeout(resolve, 0));
    return payload.insert(this.key, this.value);
  }
}
