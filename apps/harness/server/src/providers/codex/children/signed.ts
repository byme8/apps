import type { Question, ToolContent, ToolPatch, Update } from "../../../protocol";
import type { Sink } from "../../provider";
import type { SubAgentList } from "../../sub-agents";
import { said } from "../tools/results";

type Signing = { id: string; name: string; list: SubAgentList; sink: Sink };
type Asked = Extract<Update, { event: "question" }>["data"];

export class Signed {
  private readonly asked = new Set<string>();
  private readonly runs = new Set<string>();
  private readonly by: string;
  private readonly note: ToolContent[];

  constructor(private readonly signing: Signing) {
    this.by = `sub-agent ${signing.name}`;
    this.note = said(`Asked by the ${this.by}.`);
  }

  readonly take = (update: Update): void => {
    const { id, list, sink } = this.signing;

    switch (update.event) {
      case "text":
      case "thought":
      case "plan":
        list.did(id, update);
        break;
      case "tool":
        this.did(update.data);
        break;
      case "usage":
        list.progressed(id, { context: update.data.used });
        break;
      case "permission":
        this.asks(update.data.tool);
        sink({ ...update, data: { ...update.data, tool: this.signed(update.data.tool) } });
        break;
      case "question":
        this.asks(update.data.tool);
        sink({ event: "question", data: this.headed(update.data) });
        break;
      case "permissionClosed":
      case "questionClosed":
        sink(update);
        break;
      default:
    }
  };

  private did(tool: ToolPatch): void {
    const { id, list, sink } = this.signing;

    list.did(id, { event: "tool", data: tool });

    if (tool.status === "inProgress") {
      list.progressed(id, { doing: tool.title });
    }

    if (this.asked.has(tool.id)) {
      sink({ event: "tool", data: this.signed(tool) });
    }
  }

  private asks(tool: ToolPatch): void {
    this.asked.add(tool.id);

    if (tool.run) {
      this.runs.add(tool.id);
    }

    this.signing.list.did(this.signing.id, { event: "tool", data: tool });
  }

  private signed(tool: ToolPatch): ToolPatch {
    const { id, title, content, status } = tool;

    if (this.runs.has(id)) {
      return title === undefined ? tool : { ...tool, title: `${title}, asked by the ${this.by}` };
    }

    if (!content && status !== "pending") {
      return tool;
    }

    return { ...tool, content: [...this.note, ...(content ?? [])] };
  }

  private headed({ tool, questions, ...asked }: Asked): Asked {
    const { name } = this.signing;

    const named = questions.map(({ header, ...question }: Question) => ({
      ...question,
      header: header ? `${name}: ${header}` : name,
    }));

    return { ...asked, tool: this.signed(tool), questions: named };
  }
}
