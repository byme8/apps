import { RequestError, type Speed } from "../../protocol";
import type { Library } from "./library";
import type { Scenario } from "./script/step";
import { say } from "./script/steps";

export type Timing = {
  speed: Speed;
  hold?: number | undefined;
  answer?: boolean | undefined;
};

export type Order = Timing & { scenario: Scenario };

const SPEED_VARIABLE = "HARNESS_FAKE_SPEED";
const HOLD = /^@(\d+)$/;

function isSpeed(word: string | undefined): word is Speed {
  return word === "slow" || word === "real" || word === "fast";
}

export function readSpeed(word: string): Speed {
  if (!isSpeed(word)) {
    throw new RequestError("badRequest", "The speed is not known.");
  }

  return word;
}

function usualSpeed(): Speed {
  const wanted = process.env[SPEED_VARIABLE];

  return isSpeed(wanted) ? wanted : "real";
}

function withOption(order: Order, word: string): Order | undefined {
  const hold = HOLD.exec(word)?.[1];

  if (hold !== undefined) {
    return { ...order, hold: Number(hold) };
  }

  if (isSpeed(word)) {
    return { ...order, speed: word };
  }

  if (word === "yes" || word === "no") {
    return { ...order, answer: word === "yes" };
  }

  return undefined;
}

function help(library: Library): string {
  const rows = library.all().map(({ name, about }) => `| \`${name}\` | ${about} |`);

  return [
    "I am a fake agent and play scenarios. Send the name of one, for example `edit`, " +
      "`edit slow` or `questions fast yes`. In a message of several lines or with citations, " +
      "the last line counts.",
    ["| Scenario | What it shows |", "| --- | --- |", ...rows].join("\n"),
    "Options, in any order after the name:",
    [
      "- `slow`, `real` or `fast`: the speed. `fast` has no waits. " +
        `\`${SPEED_VARIABLE}\` sets the usual one, which is now \`${usualSpeed()}\`.`,
      "- `@3`: stop after three steps and hold the turn open until you press Stop.",
      "- `yes` or `no`: answer every request in advance, so that the scenario does not wait.",
    ].join("\n"),
  ].join("\n\n");
}

export function helpOrder(library: Library): Order {
  const scenario = { name: "help", about: "What can be played", steps: [say(help(library))] };

  return { scenario, speed: usualSpeed() };
}

export function readMessage(text: string, library: Library): Order | undefined {
  const lastLine = text.trim().split("\n").at(-1) ?? "";
  const [name, ...options] = lastLine.trim().toLowerCase().split(/\s+/);
  const scenario = library.find(name);
  let order: Order | undefined = scenario && { scenario, speed: usualSpeed() };

  for (const option of options) {
    order = order && withOption(order, option);
  }

  return order;
}
