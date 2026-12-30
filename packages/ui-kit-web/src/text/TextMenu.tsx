import { Fragment, useCallback, useEffect, useState } from "react";

import { MenuAt, MenuItem, MenuSeparator, type Point } from "../menu";
import { hasPopup, isMenuKey } from "../place";
import {
  backTo,
  ENTRIES,
  fieldAt,
  possible,
  selectAgain,
  type Selected,
  type TextAct,
  type TextField,
} from "./textActs";

type Opened = { at: Point; can: Set<TextAct>; field: TextField; selected: Selected };

function opened(field: TextField, at: Point): Opened {
  const selected = { start: field.selectionStart, end: field.selectionEnd };

  return { at, can: possible(field), field, selected };
}

function follow(open: (what: Opened) => void): () => void {
  const ended = new AbortController();
  const { signal } = ended;

  const byMouse = ({ target, clientX, clientY }: MouseEvent): void => {
    const field = fieldAt(target);

    if (field) {
      field.focus({ preventScroll: true });
      open(opened(field, { x: clientX, y: clientY }));
    }
  };

  const byKey = (event: KeyboardEvent): void => {
    const field = fieldAt(event.target);

    if (field && isMenuKey(event) && !hasPopup()) {
      const { left, bottom } = field.getBoundingClientRect();

      event.preventDefault();
      open(opened(field, { x: left, y: bottom }));
    }
  };

  document.addEventListener("contextmenu", byMouse, { signal });
  document.addEventListener("keydown", byKey, { signal });

  return () => ended.abort();
}

type ActsProps = { onClose: () => void; onPaste: () => void; shown: Opened };

function Acts({ shown, onClose, onPaste }: ActsProps) {
  const { at, can, field, selected } = shown;
  const goBack = useCallback(() => backTo(field), [field]);

  const carryOut = (act: TextAct): void => {
    selectAgain(field, selected);

    if (act === "paste") {
      onPaste();
    } else {
      document.execCommand(act);
    }
  };

  return (
    <MenuAt at={at} label="Text" onClose={onClose} onGone={goBack}>
      {ENTRIES.map(({ act, label, keys, isFirst }) => (
        <Fragment key={act}>
          {isFirst && <MenuSeparator />}
          <MenuItem disabled={!can.has(act)} keys={keys} onClick={() => carryOut(act)}>
            {label}
          </MenuItem>
        </Fragment>
      ))}
    </MenuAt>
  );
}

export function TextMenu({ onPaste }: { onPaste: () => void }) {
  const [shown, setShown] = useState<Opened | null>(null);

  useEffect(() => follow(setShown), []);

  return shown && <Acts onClose={() => setShown(null)} onPaste={onPaste} shown={shown} />;
}
