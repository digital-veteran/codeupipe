// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Payload, Tap } from "../../../../packages/codeupipe-ts/src/index.ts";

/** throw an Error, as an async step ("async": true in a case) */
export class AsyncFailTap implements Tap {
  readonly message: string;

  constructor(message: string) {
    this.message = message;
  }

  async observe(_payload: Payload): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve, 0));
    throw new Error(this.message);
  }
}
