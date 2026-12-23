import type { Message } from "../../provider";
import { usualSpeed } from "../environment";
import type { Library } from "../library";
import { type Order, helpOrder, readMessage } from "../message";
import { say } from "../script/steps";
import type { Stage } from "../session/stage";
import { type Typed, typed } from "./commands";
import { imagesSaid, mentionsSaid } from "./mentions";

export type Talk = { library: Library; stage: Stage; hasConsole: boolean };

function saying(texts: string[]): Order {
  const steps = texts.map((text) => say(text));

  return { scenario: { name: "answer", about: "An answer", steps }, speed: usualSpeed() };
}

function commandOrder({ name, args }: Typed, { library, stage }: Talk): Order {
  if (name === "play") {
    return readMessage(args, library) ?? saying(["Play which scenario? Try `/play edit`."]);
  }

  if (name === "review") {
    return saying(["I looked over the changes and found nothing to fix."]);
  }

  if (name === "deploy" && stage.commands.has(name)) {
    return saying([`Deployed to ${args === "" ? "staging" : args}.`]);
  }

  return saying([`I do not know /${name}.`]);
}

export function isClear(text: string): boolean {
  return typed(text)?.name === "clear";
}

export function orderFor({ text, images }: Message, talk: Talk): Order | undefined {
  const command = typed(text);

  if (command) {
    return commandOrder(command, talk);
  }

  const named = readMessage(text, talk.library);

  if (named) {
    return named;
  }

  const answers = [imagesSaid(images), mentionsSaid(text, (path) => talk.stage.placed(path))];
  const said = answers.filter((answer) => answer !== undefined);

  if (said.length > 0) {
    return saying(said);
  }

  return talk.hasConsole ? undefined : helpOrder(talk.library);
}
