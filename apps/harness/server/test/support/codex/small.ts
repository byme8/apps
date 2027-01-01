import { type Tell, opened } from "./answers";
import type { PlayedCodex } from "./played";

const SMALL_THREAD = "small-thread";

export function playSmall(codex: PlayedCodex, answer: () => object | Promise<object>): void {
  const { "thread/start": starts, "turn/start": begins } = codex.answers;

  codex.answers["thread/start"] = (params, tell) => {
    return params.ephemeral ? opened({ thread: { id: SMALL_THREAD } }) : starts?.(params, tell);
  };

  codex.answers["turn/start"] = async (params, tell) => {
    if (params.threadId !== SMALL_THREAD) {
      return begins?.(params, tell);
    }

    told(tell, await answer());

    return { turn: { id: "small-turn" } };
  };
}

function told(tell: Tell, answer: object): void {
  const item = { type: "agentMessage", id: "small", text: JSON.stringify(answer) };
  const turn = { id: "small-turn", status: "completed" };

  tell("item/completed", { threadId: SMALL_THREAD, item });
  tell("turn/completed", { threadId: SMALL_THREAD, turn });
}
