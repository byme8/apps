import { Button } from "@nobs/ui-kit-web/button";
import { ListPlusIcon } from "lucide-react";

import { intend } from "../../link/store";

const DOES = "New group";

export function NewGroupButton({ isListed }: { isListed: boolean }) {
  return (
    <Button
      aria-label={DOES}
      data-tip={DOES}
      disabled={!isListed}
      onClick={() => intend({ kind: "newGroup", with: null })}
      size="icon-sm"
      variant="ghost-muted"
    >
      <ListPlusIcon />
    </Button>
  );
}
