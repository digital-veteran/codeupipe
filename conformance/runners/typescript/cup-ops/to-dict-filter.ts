// Added by Digital Veteran (2026) to orchestrate-solutions/codeupipe.
import type { Filter, Payload } from "../../../../packages/codeupipe-ts/src/index.ts";

/** insert to = toDict() */
export class ToDictFilter implements Filter {
  readonly to: string;

  constructor(to: string) {
    this.to = to;
  }

  call(payload: Payload): Payload {
    return payload.insert(this.to, payload.toDict());
  }
}
