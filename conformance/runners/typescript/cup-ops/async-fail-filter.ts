// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** throw an Error, as an async step ("async": true in a case) */
export class AsyncFailFilter implements Filter {
  readonly message: string;

  constructor(message: string) {
    this.message = message;
  }

  async call(_payload: Payload): Promise<Payload> {
    await new Promise((resolve) => setTimeout(resolve, 0));
    throw new Error(this.message);
  }
}
