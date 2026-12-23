import type { Answer, Heard } from "../../../protocol";
import { answerText } from "../../checks";
import type { Hand } from "../session/hand";
import type { Stage } from "../session/stage";

type Tell = (what: Heard) => void;

export class Answering {
  constructor(
    private readonly stage: Stage,
    private readonly hand: Hand,
    private readonly tell: Tell,
  ) {}

  answer(request: number, choice: string): void {
    const { requests, work } = this.stage;
    const asked = work.asked(request);
    const offered = requests.permissions.keptFor(request) ?? [];

    requests.answer(request, choice);

    if (asked) {
      const name = offered.find(({ id }) => id === choice)?.name ?? choice;

      this.hand.answered(asked.id);
      this.tell({ kind: "answer", asked: asked.asked, choice: name });
    }
  }

  reply(request: number, answers: Answer[] | null): void {
    const asked = this.stage.work.asked(request);

    this.stage.requests.reply(request, answers);

    if (asked) {
      const texts = answers && answers.map(answerText);

      this.hand.answered(asked.id);
      this.tell({ kind: "reply", asked: asked.asked, answers: texts });
    }
  }
}
