import { useLayoutEffect } from "react";

import { PANEL } from "../composer/surface";
import { useBody, useRequests } from "../link/store";
import type { Request } from "../link/types";
import { Choices } from "./Choices";
import { Head } from "./Head";
import { Permission } from "./Permission";
import { Questions } from "./Questions";
import { type Place, stepOf } from "./shown";
import { followRequests, usePlace, useView } from "./view";
import { headOf } from "./words";

const NO_ENTRY = -1;
const MOST_OF_PANE = 0.45;
const BODY = "min-h-0 shrink overflow-y-auto overscroll-contain pt-0.5";

function Shown({ request, place, count }: { request: Request; place: Place; count: number }) {
  const { id, entry, ask } = request;
  const room = useView((view) => view.room);
  const command = useBody(entry ?? NO_ENTRY)?.command ?? null;
  const at = stepOf(place, request);
  const words = headOf(request, at, command);
  const maxHeight = room > 0 ? room * MOST_OF_PANE : undefined;

  return (
    <div className={PANEL} role="group" aria-label={words.label} data-requests>
      <Head count={count} place={place} request={request} words={words} />
      {!place.isFolded && (
        <div className={BODY} key={`${id} ${at}`} style={{ maxHeight }}>
          {ask.kind === "permission" ? (
            <Permission ask={ask} request={request} />
          ) : (
            <Questions question={ask.questions[at]} />
          )}
        </div>
      )}
      {!place.isFolded && ask.kind === "permission" && (
        <Choices choices={ask.choices} key={id} request={id} />
      )}
    </div>
  );
}

export function Requests() {
  const requests = useRequests();
  const place = usePlace();
  const request = requests.find(({ id }) => id === place?.shown);

  useLayoutEffect(followRequests, []);

  return (
    request &&
    place && (
      <div className="column flex min-h-0 shrink flex-col pt-2">
        <Shown count={requests.length} place={place} request={request} />
      </div>
    )
  );
}
