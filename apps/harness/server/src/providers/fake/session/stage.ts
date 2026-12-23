import { resolve } from "node:path";

import type { ToolContent } from "../../../protocol";
import type { Sink } from "../../provider";
import { Recording } from "../keeping/record";
import { Allowed } from "../options/allowed";
import { Options } from "../options/options";
import type { Store } from "../store";
import { Commands } from "../talk/commands";
import { Requests } from "./requests";
import { Work } from "./work";

export type Place = { id: string; prefix: string; folder: string; sink: Sink; store: Store };

export class Stage {
  readonly options = new Options();
  readonly allowed = new Allowed(this.options);
  readonly requests = new Requests();
  readonly commands = new Commands();
  readonly keeping: Recording;
  readonly work: Work;
  readonly sink: Sink;
  private lastId = 0;

  constructor(
    private readonly place: Place,
    changed: () => void,
  ) {
    this.keeping = new Recording(place.store, place.id, place.sink);
    this.sink = place.sink;
    this.work = new Work(changed);
  }

  nextId(): string {
    this.lastId += 1;

    return `${this.place.prefix}-${this.lastId}`;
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
