import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

import type { Ask, ToolContent } from "../../../protocol";
import type { Host, Sink } from "../../provider";
import { SubAgentList } from "../../sub-agents";
import { cacheSeconds } from "../environment";
import { Recording } from "../keeping/record";
import { tellSession } from "../limits";
import { Allowed } from "../options/allowed";
import { Options } from "../options/options";
import type { Persona } from "../persona";
import { HandPages } from "../script/pages";
import type { Card, CardFromDisk } from "../script/step";
import { Shells } from "../shells/shells";
import type { Store } from "../store";
import { subAgentSink } from "../sub-agent";
import { withSymbols } from "../symbols";
import { Commands } from "../talk/commands";
import { senderOf } from "../talk/from-agent";
import { Requests } from "./requests";
import { Work } from "./work";

const CONTEXT_SIZE = 200_000;
const COMPACTS_AT = 167_000;
const USED_AT_START = 18_400;
const USED_BY_TURN = 6_200;
const USED_AFTER_COMPACTING = 21_600;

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
  readonly pages: HandPages;
  readonly keeping: Recording;
  readonly work: Work;
  readonly subAgents: SubAgentList;
  readonly shells: Shells;
  readonly sink: Sink;
  readonly ask: Ask;
  sender: number | undefined;
  private isWorkingBehind = false;
  private runsBehind = 0;
  private readonly ids = { last: 0 };
  private used = USED_AT_START;

  constructor(
    private readonly place: Place,
    changed: () => void,
    readonly living: AbortSignal,
  ) {
    this.persona = place.persona;
    this.options = new Options(place.persona);
    this.allowed = new Allowed(this.options);
    this.commands = new Commands(place.persona);
    this.pages = new HandPages(place.id);
    this.keeping = new Recording(place.store, place.id, place.sink);
    this.sink = place.sink;
    this.ask = withSymbols(place);
    this.work = new Work(changed);
    this.subAgents = new SubAgentList(place.sink);
    this.shells = new Shells(place.sink, place.folder);
  }

  heardFrom(text: string): void {
    this.sender = senderOf(text) ?? this.sender;
  }

  setBackground(wanted: boolean): void {
    const working = wanted || this.runsBehind > 0;

    if (working !== this.isWorkingBehind) {
      this.isWorkingBehind = working;
      this.sink({ event: "background", data: { working } });
    }
  }

  stoppedBehind(): void {
    this.isWorkingBehind = false;
    this.setBackground(false);
  }

  countRun(by: 1 | -1): void {
    this.runsBehind += by;
    this.setBackground(false);
  }

  inside(id: string): Stage {
    return Object.create(this, { sink: { value: subAgentSink(this, id) } }) as Stage;
  }

  nextId(): string {
    this.ids.last += 1;

    return `${this.place.prefix}-${this.ids.last}`;
  }

  placed(path: string): string {
    return resolve(this.place.folder, path);
  }

  pathsOf({ path, before }: Card): string[] {
    if (path !== undefined) {
      return [this.placed(path)];
    }

    return before.flatMap((item) => (item.kind === "diff" ? [this.placed(item.value.path)] : []));
  }

  read(path: string): Promise<string> {
    return readFile(this.placed(path), "utf8");
  }

  async cardOf(card: Card | CardFromDisk): Promise<Card> {
    return typeof card === "function" ? card(this) : card;
  }

  async write(path: string, content: string): Promise<void> {
    const file = this.placed(path);

    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, content);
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
    this.tellUsage();
  }

  compact(before: number, text: string): void {
    const id = this.nextId();

    this.used = USED_AFTER_COMPACTING;
    this.sink({ event: "compacted", data: { id, automatic: true, before } });
    this.sink({ event: "summary", data: { id, text } });
    this.tellUsage();
  }

  tellLimits(used: number): void {
    this.sink({ event: "limits", data: { windows: tellSession(used) } });
  }

  private tellUsage(): void {
    const kept = cacheSeconds();
    const cache = kept === undefined ? {} : { cacheSeconds: kept };
    const data = { used: this.used, size: CONTEXT_SIZE, compactsAt: COMPACTS_AT, ...cache };

    this.sink({ event: "usage", data });
  }
}
