import { Button } from "@nobs/ui-kit-web/button";
import { LayoutListIcon } from "lucide-react";
import { useEffect } from "react";

import { useSeen } from "../link/store";
import { provide } from "../shell/keys";
import { DETAILS_TIP } from "../shell/words";
import { toggleCard, useCardPlace } from "./card";

function Toggle() {
  const isShown = useCardPlace() !== "hidden";

  useEffect(() => provide("details", toggleCard), []);

  return (
    <Button
      aria-expanded={isShown}
      aria-label="Thread details"
      data-tip={DETAILS_TIP}
      data-tip-side="bottom"
      onClick={toggleCard}
      size="icon-sm"
      variant="ghost-muted"
    >
      <LayoutListIcon />
    </Button>
  );
}

export function DetailsButton() {
  const isKnown = useSeen(({ head }) => head !== null && head.unknownAgent === null);
  const isLarge = useSeen(({ large }) => large !== null);

  return isKnown && !isLarge && <Toggle />;
}
