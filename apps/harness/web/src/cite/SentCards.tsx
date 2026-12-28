import type { Citation } from "../link/types";
import { Card } from "./Card";

export function SentCards({ citations }: { citations: Citation[] }) {
  return (
    <div aria-label="Citations" className="flex min-w-0 flex-col gap-2" role="group">
      {citations.map((citation, at) => (
        <Card
          citation={citation}
          comment={
            citation.comment !== "" && (
              <p className="readable whitespace-pre-wrap wrap-anywhere text-reading">
                {citation.comment}
              </p>
            )
          }
          key={citation.id}
          number={at + 1}
        />
      ))}
    </div>
  );
}
