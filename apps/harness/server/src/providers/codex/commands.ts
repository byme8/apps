import { log, logError } from "../../log";
import type { AgentCommand } from "../../protocol";
import { within } from "../process";
import type { Message, Sink } from "../provider";
import type { Link } from "./link/link";
import { type Skill, skillsRead } from "./link/types";

type Desk = { link: () => Link; sink: Sink; folder: string };

const COMPACT: AgentCommand = {
  name: "compact",
  description: "Shorten the conversation to a summary, to free context",
};

const LIST_WAIT_MS = 5_000;
const COMMAND = /^\s*\/(\S+)(?=\s|$)/;

export function isCompact({ text, images }: Message): boolean {
  return text.trim() === `/${COMPACT.name}` && images.length === 0;
}

function commandFrom({ name, description, shortDescription, interface: shown }: Skill) {
  return { name, description: shown?.shortDescription ?? shortDescription ?? description };
}

export class Commands {
  private skills: Skill[] = [];
  private reads = 0;
  private listed: Promise<void> = Promise.resolve();

  constructor(private readonly desk: Desk) {}

  refresh(): void {
    this.reads += 1;
    this.listed = this.read(this.reads);
  }

  async inputOf({ text, images, context }: Message): Promise<object[]> {
    const picked = COMMAND.exec(text)?.[1];

    if (picked !== undefined) {
      await within(LIST_WAIT_MS, this.listed);
    }

    const skill = this.skills.find(({ name }) => name === picked);
    const said = skill ? text.replace("/", "$") : text;
    const texts = [context, said].filter((written) => written?.trim());

    return [
      ...texts.map((written) => ({ type: "text", text: written, text_elements: [] })),
      ...images.map(({ mime, data }) => ({ type: "image", url: `data:${mime};base64,${data}` })),
      ...(skill ? [{ type: "skill", name: skill.name, path: skill.path }] : []),
    ];
  }

  private async read(read: number): Promise<void> {
    try {
      const params = { cwds: [this.desk.folder] };
      const { data } = await this.desk.link().request("skills/list", params, skillsRead);

      if (read !== this.reads) {
        return;
      }

      this.keep(data.flatMap(({ skills }) => skills));

      for (const { path, message } of data.flatMap(({ errors }) => errors)) {
        log(`codex: the skill ${path} cannot be used: ${message}`);
      }
    } catch (error) {
      logError("codex: the list of skills", error);
    }

    this.desk.sink({ event: "commands", data: [COMPACT, ...this.skills.map(commandFrom)] });
  }

  private keep(found: Skill[]): void {
    const named = new Map<string, Skill>();

    for (const skill of found) {
      if (skill.enabled && skill.name !== COMPACT.name && !named.has(skill.name)) {
        named.set(skill.name, skill);
      }
    }

    this.skills = [...named.values()];
  }
}
