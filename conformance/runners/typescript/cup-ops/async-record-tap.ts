// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Payload, Tap } from "../../../../packages/codeupipe-ts/src/index.ts";
import { TAPS } from "./sink.ts";

/** write key to the sink, as an async step ("async": true in a case) */
export class AsyncRecordTap implements Tap {
  readonly key: string;

  constructor(key: string) {
    this.key = key;
  }

  async observe(payload: Payload): Promise<void> {
    await new Promise((resolve) => setTimeout(resolve, 0));
    TAPS.push(payload.get(this.key));
  }
}
