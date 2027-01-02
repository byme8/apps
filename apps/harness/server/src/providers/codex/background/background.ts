import type { Ask, Update } from "../../../protocol";
import { OWN_BEGAN, ownEnded } from "../../own-turn";
import type { Message, Sink } from "../../provider";
import { TaskList } from "../../tasks";
import type { Reported } from "../../tools/workers/runs";
import type { Link } from "../link/link";
import { Behind } from "../session/behind";
import type { Turns } from "../session/turns";
import { BackgroundCommands } from "./commands";
import { News } from "./news";
import { withoutRuns } from "./notices";
import { runEnding } from "./told";

type Desk = { sink: Sink; ask: Ask; link: () => Link; turns: () => Turns };

export class Background {
  readonly commands: BackgroundCommands;
  readonly news: News;
  readonly tasks: TaskList;
  readonly set: Behind["set"];
  readonly stopped: Behind["stopped"];

  constructor(private readonly desk: Desk) {
    const { sink, ask, link, turns } = desk;
    const { set, stopped } = new Behind(sink);

    this.set = set;
    this.stopped = stopped;
    this.tasks = new TaskList(sink);

    this.news = new News({
      ask,
      inTurn: () => turns().running !== undefined,
      gathers: (isWorking) => set("news", isWorking),
    });

    this.commands = new BackgroundCommands({
      sink,
      link,
      list: this.tasks,
      ended: (ending) => this.news.add(ending),
    });
  }

  ownTurnBegan(): void {
    this.set("turn", true);
    this.desk.sink(OWN_BEGAN);
  }

  ownTurnEnded(end: Update | undefined): void {
    if (end) {
      this.desk.sink(ownEnded(end));
    }

    this.set("turn", false);
  }

  readonly runTold = (reported: Reported): void => {
    this.news.add(runEnding(reported));
  };

  carriedBy(message: Message): Message {
    this.tasks.forgetEnded();

    const { text, runs } = this.news.carry();
    const given = message.context && withoutRuns(message.context, runs);
    const context = [text, given].filter(Boolean).join("\n\n");

    return { ...message, context };
  }

  end(): void {
    this.news.hold();
    this.commands.lost();
    this.tasks.stopAll();
  }
}
