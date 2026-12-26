import type { Sink } from "../provider";
import type { Stage } from "./session/stage";

export function subAgentSink(stage: Stage, id: string): Sink {
  const asked = new Set<string>();

  return (update) => {
    switch (update.event) {
      case "text":
      case "thought":
      case "plan":
        stage.subAgents.did(id, update);
        break;
      case "tool":
        stage.subAgents.did(id, update);

        if (asked.has(update.data.id)) {
          stage.sink(update);
        }

        break;
      case "permission":
      case "question":
        asked.add(update.data.tool.id);
        stage.sink(update);
        break;
      default:
        stage.sink(update);
    }
  };
}
