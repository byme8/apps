import { AroundMenu, MenuItem } from "@nobs/ui-kit-web/menu";
import { CopyIcon } from "lucide-react";
import { type ReactElement, useState } from "react";

import { textForMenu } from "./select/text";
import { copiesLater } from "./select/whole";

export function CopyMenu({ children }: { children: ReactElement }) {
  const [selected, setSelected] = useState("");

  return (
    <AroundMenu
      items={
        <MenuItem
          disabled={selected === ""}
          onClick={() => {
            if (!copiesLater()) {
              void navigator.clipboard.writeText(selected);
            }
          }}
        >
          <CopyIcon />
          Copy
        </MenuItem>
      }
      onOpenChange={(isOpen) => {
        if (isOpen) {
          setSelected(textForMenu());
        }
      }}
    >
      {children}
    </AroundMenu>
  );
}
