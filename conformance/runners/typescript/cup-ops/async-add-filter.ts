// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** key = (key, or 0) + by, as an async step ("async": true in a case) */
export class AsyncAddFilter implements Filter {
  readonly key: string;
  readonly by: number;

  constructor(key: string, by: number) {
    this.key = key;
    this.by = by;
  }

  async call(payload: Payload): Promise<Payload> {
    await new Promise((resolve) => setTimeout(resolve, 0));
    return payload.insert(this.key, payload.get<number>(this.key, 0) + this.by);
  }
}
