import { resolve } from "node:path";

import type { Ask, ToolContent } from "../../../protocol";
import type { Host, Sink } from "../../provider";
import { Recording } from "../keeping/record";
import { Allowed } from "../options/allowed";
import { Options } from "../options/options";
import type { Persona } from "../persona";
import type { Store } from "../store";
import { Commands } from "../talk/commands";
import { Requests } from "./requests";
import { Work } from "./work";

const CONTEXT_SIZE = 200_000;
const USED_AT_START = 18_400;
const USED_BY_TURN = 6_200;

export type Place = Host & {
  id: string;
  prefix: string;
  store: Store;
  persona: Persona;
};

export class Stage {
  readonly persona: Persona;
  readonly options: Options;
  readonly allowed: Allowed;
  readonly requests = new Requests();
  readonly commands: Commands;
  readonly keeping: Recording;
  readonly work: Work;
  readonly sink: Sink;
  readonly ask: Ask;
  private lastId = 0;
  private used = USED_AT_START;

  constructor(
    private readonly place: Place,
    changed: () => void,
  ) {
    this.persona = place.persona;
    this.options = new Options(place.persona);
    this.allowed = new Allowed(this.options);
    this.commands = new Commands(place.persona);
    this.keeping = new Recording(place.store, place.id, place.sink);
    this.sink = place.sink;
    this.ask = place.ask;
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

  sendUsage(): void {
    this.used = Math.min(this.used + USED_BY_TURN, CONTEXT_SIZE);
    this.sink({ event: "usage", data: { used: this.used, size: CONTEXT_SIZE } });
  }
}
