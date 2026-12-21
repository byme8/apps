import { resolve } from "node:path";

import type { ToolContent } from "../../../protocol";
import type { Sink } from "../../provider";
import { Allowed } from "../options/allowed";
import { Options } from "../options/options";
import { Requests } from "./requests";
import { Work } from "./work";

export type Place = { id: string; folder: string; sink: Sink };

export class Stage {
  readonly options = new Options();
  readonly allowed = new Allowed(this.options);
  readonly requests = new Requests();
  readonly work: Work;
  readonly sink: Sink;
  private lastId = 0;

  constructor(
    private readonly place: Place,
    changed: () => void,
  ) {
    this.sink = place.sink;
    this.work = new Work(changed);
  }

  nextId(): string {
    this.lastId += 1;

    return `${this.place.id}-${this.lastId}`;
  }

  placed(path: string): string {
    return resolve(this.place.folder, path);
  }

  shown(content: ToolContent[]): ToolContent[] {
    return content.map((item) => {
      if (item.kind !== "diff") {
        return item;
      }

      return { kind: "diff", value: { ...item.value, path: this.placed(item.value.path) } };
    });
  }

  sendOptions(): void {
    this.sink({ event: "options", data: this.options.list() });
  }
}
