import type { Level } from "../../../protocol/agents";
import type { Sink } from "../../provider";
import type { Background } from "../background/background";
import type { Children } from "../children/children";
import type { CodexLimits } from "../limits";
import type { Link } from "../link/link";
import { PLAN } from "../options/modes";
import { Requests } from "../permissions/requests";
import type { Title } from "../title";
import { levelOf } from "../symbols/caller";
import { Rows } from "../tools/rows";
import { Notices } from "./notices";
import type { Turns } from "./turns";

type Desk = {
  folder: string;
  sink: Sink;
  link: () => Link;
  turns: () => Turns;
  children: () => Children;
  background: Background;
  thread: () => string;
  skillsChanged: () => void;
  limits: CodexLimits;
  title: Title;
  isOver: () => boolean;
  turnCompleted: (params: unknown) => void;
};

export class Main {
  readonly rows: Rows;
  readonly requests: Requests;
  readonly notices: Notices;
  readonly level: () => Level;

  constructor(desk: Desk) {
    const { folder, sink, link, turns, children, limits, title, background } = desk;

    this.level = () => levelOf(turns().running?.mode);
    this.rows = new Rows({ folder, sink });

    this.requests = new Requests({
      rows: this.rows,
      sink,
      ...{ link, thread: desk.thread },
      level: this.level,
      isPlan: () => turns().running?.mode === PLAN,
      isStopping: () => desk.isOver() || turns().running?.interrupted === true,
      nextRequest: () => children().nextRequest(),
      tell: (text, wakes) => turns().tell(text, wakes),
    });

    this.notices = new Notices({
      rows: this.rows,
      sink,
      resolved: (params) => this.requests.resolved(params),
      childItem: (item, isDone) => children().item(this.rows, item, isDone),
      asksAside: this.requests.questions.askAside,
      turnStarted: (id) => turns().running?.started(id),
      turnCompleted: desk.turnCompleted,
      messageRead: (uuid) => turns().read(uuid),
      responded: () => background.news.responded(),
      commandTold: (item, isDone) => {
        if (isDone) {
          background.commands.completed(item, true);
        } else {
          background.commands.started({ thread: desk.thread() }, item);
        }
      },
      isCompacting: () => turns().running?.isCompacting === true,
      skillsChanged: desk.skillsChanged,
      limitsUpdated: (params) => limits.updated(params, sink),
      named: (params) => title.named(params),
    });
  }
}
