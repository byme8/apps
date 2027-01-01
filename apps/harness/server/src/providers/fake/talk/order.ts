import type { LookUp } from "../../../protocol";
import type { Message } from "../../provider";
import { usualSpeed } from "../environment";
import type { Library } from "../library";
import { type Order, helpOrder, lastLineOf, readMessage } from "../message";
import { compactNow } from "../scenarios/around/compacting";
import { lookUp, say } from "../script/steps";
import type { Stage } from "../session/stage";
import { contextCounted, lookUpAsked, quotedContext } from "./asked";
import { type Typed, typed } from "./commands";
import { imagesSaid, mentionsSaid } from "./mentions";

export type Talk = { library: Library; stage: Stage; hasConsole: boolean };

export function saying(texts: string[]): Order {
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

  if (name === "compact" && stage.commands.has(name)) {
    return { scenario: compactNow, speed: usualSpeed() };
  }

  return saying([`I do not know /${name}.`]);
}

export function isClear(text: string): boolean {
  return typed(text)?.name === "clear";
}

function looking(what: LookUp): Order {
  const scenario = { name: "asked", about: "A look-up", steps: [lookUp(what)] };

  return { scenario, speed: usualSpeed() };
}

function counted(context: string | undefined, order: Order): Order {
  if (context === undefined) {
    return order;
  }

  const steps = [say(contextCounted(context)), ...order.scenario.steps];

  return { ...order, scenario: { ...order.scenario, steps } };
}

function usualOrder({ text, images }: Message, talk: Talk): Order | undefined {
  const answers = [imagesSaid(images), mentionsSaid(text, (path) => talk.stage.placed(path))];
  const said = answers.filter((answer) => answer !== undefined);

  if (said.length > 0) {
    return saying(said);
  }

  return talk.hasConsole ? undefined : helpOrder(talk.library, talk.stage.persona);
}

export function orderFor(message: Message, talk: Talk): Order | undefined {
  const { text, context } = message;
  const command = typed(text);
  const isPlain = isClear(text) && !talk.stage.persona.knowsClear;

  if (command && !isPlain) {
    const order = commandOrder(command, talk);

    return command.name === "play" ? order : counted(context, order);
  }

  const line = lastLineOf(text).trim();

  if (line.toLowerCase() === "context") {
    return saying([quotedContext(talk.stage.keeping.context)]);
  }

  const asked = lookUpAsked(line);

  if (asked) {
    return looking(asked);
  }

  const named = readMessage(text, talk.library);

  if (named) {
    return named;
  }

  const usual = usualOrder(message, talk);

  return usual && counted(context, usual);
}
