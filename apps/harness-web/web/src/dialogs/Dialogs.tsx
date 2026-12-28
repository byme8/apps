import { useEffect } from "react";

import type { Dialog } from "../link/types";
import { NotesDialog } from "../notes/NotesDialog";
import { goBack } from "../shell/places";
import { ConfirmDialog } from "./ConfirmDialog";
import { NameDialog } from "./NameDialog";
import { ParentDialog } from "./ParentDialog";

function GoesBack() {
  useEffect(() => () => void setTimeout(goBack), []);

  return null;
}

function Shown({ dialog }: { dialog: Dialog }) {
  switch (dialog.kind) {
    case "confirm":
      return <ConfirmDialog dialog={dialog} key={dialog.number} />;
    case "name":
      return <NameDialog dialog={dialog} key={dialog.number} />;
    case "parents":
      return <ParentDialog dialog={dialog} key={dialog.number} />;
    case "notes":
      return <NotesDialog dialog={dialog} key={dialog.number} />;
  }
}

export function Dialogs({ dialog }: { dialog: Dialog | null }) {
  return (
    dialog && (
      <>
        <GoesBack />
        <Shown dialog={dialog} />
      </>
    )
  );
}
