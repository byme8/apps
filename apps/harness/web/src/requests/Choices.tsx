import { Button } from "@nobs/ui-kit-web/button";

import { intendHere } from "../link/store";
import type { Offered } from "../link/types";
import { keepFocus } from "./focus";
import { isMeant, useShownAt } from "./meant";

const CHOICE = "h-auto min-h-7 max-w-full whitespace-normal py-1 text-start text-sm sm:h-auto";

export function Choices({ request, choices }: { request: number; choices: Offered[] }) {
  const shownAt = useShownAt();
  const main = choices.findIndex(({ allows }) => allows);

  return (
    <div className="flex shrink-0 flex-wrap justify-end gap-2 px-3 pt-2.5 pb-3">
      {choices.map(({ id, name }, at) => (
        <Button
          className={CHOICE}
          key={id}
          onClick={(event) => {
            if (isMeant(event, shownAt.current)) {
              intendHere((thread) => ({ kind: "answer", thread, request, choice: id }));
            }
          }}
          onMouseDown={keepFocus}
          tabIndex={0}
          variant={at === main ? "default" : "outline"}
        >
          {name}
        </Button>
      ))}
    </div>
  );
}
