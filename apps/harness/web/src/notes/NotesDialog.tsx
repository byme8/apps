import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@nobs/ui-kit-web/alert-dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { isMac } from "@nobs/ui-kit-web/platform";
import { type KeyboardEvent, type RefObject, useEffect, useLayoutEffect, useRef } from "react";

import type { NotesDialog as Shown } from "../link/types";
import { Count } from "./Count";
import { Theirs } from "./Theirs";
import {
  followNotes,
  hearNotes,
  lengthOf,
  LONGEST_NOTES,
  saveNotes,
  sendNotes,
  takeStep,
  typeNotes,
  useNotes,
} from "./typing";

const ABOUT = "Every thread in this group gets them with its next message.";
const GONE = "This group is not there any more. Copy the text if you still need it.";
const PLACEHOLDER = "What should every agent in this group know?";
const SAVE_TIP = isMac ? "Save (Cmd+Enter)" : "Save (Ctrl+Enter)";

const FIELD = [
  "field-sizing-content block w-full shrink-0 resize-none rounded-lg border border-input",
  "bg-background px-3 py-2 text-reading shadow-xs/5 outline-none ring-ring/24",
  "placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px]",
  "min-h-[calc(clamp(3lh,100vh-330px,10lh)+18px)] dark:bg-input/32",
  "max-h-[calc(clamp(3lh,100vh-330px,18lh)+18px)]",
].join(" ");

type FieldRef = RefObject<HTMLTextAreaElement | null>;

function useNotesOf(dialog: Shown): string {
  const { dialog: known, text } = useNotes();

  useEffect(() => followNotes(), []);
  useLayoutEffect(() => hearNotes(dialog), [dialog]);

  return known === dialog.number ? text : dialog.text;
}

function useCanSave({ canSave, isGone, theirs }: Shown, text: string): boolean {
  const isUnsent = useNotes((notes) => notes.isUnsent || notes.onItsWay !== null);

  return !isGone && !theirs && (canSave || isUnsent) && lengthOf(text) <= LONGEST_NOTES;
}

function Leaving({ keep }: { keep: RefObject<HTMLButtonElement | null> }) {
  return (
    <>
      <p className="min-w-0 flex-1 self-center text-sm">Your changes are not saved.</p>
      <Button onClick={() => takeStep("keepEditing")} ref={keep}>
        Keep editing
      </Button>
      <Button onClick={() => takeStep("discard")} variant="destructive">
        Discard
      </Button>
    </>
  );
}

function Saving({ canSave }: { canSave: boolean }) {
  return (
    <>
      <Button onClick={() => takeStep("leave")}>Cancel</Button>
      <Button data-tip={SAVE_TIP} disabled={!canSave} onClick={saveNotes} variant="default">
        Save
      </Button>
    </>
  );
}

function useFocusOfLeaving(isLeaving: boolean, field: FieldRef) {
  const keep = useRef<HTMLButtonElement>(null);
  const wasLeaving = useRef(false);

  useEffect(() => {
    if (isLeaving) {
      keep.current?.focus();
    } else if (wasLeaving.current) {
      field.current?.focus();
    }

    wasLeaving.current = isLeaving;
  }, [isLeaving, field]);

  return keep;
}

function atEnd({ currentTarget }: { currentTarget: HTMLTextAreaElement }): void {
  const { value } = currentTarget;

  if (currentTarget.dataset.met === undefined) {
    currentTarget.dataset.met = "";
    currentTarget.setSelectionRange(value.length, value.length);
  }
}

function usePress(isLeaving: boolean, canSave: boolean) {
  return (event: KeyboardEvent): void => {
    const { altKey, ctrlKey, key, metaKey, shiftKey } = event;
    const isCommand = isMac ? metaKey && !ctrlKey : ctrlKey && !metaKey;

    if (isOfInputMethod(event.nativeEvent)) {
      return;
    }

    if (key === "Escape" && isLeaving) {
      event.stopPropagation();
      takeStep("keepEditing");
    } else if (key === "Enter" && isCommand && !altKey && !shiftKey) {
      event.preventDefault();

      if (canSave) {
        saveNotes();
      }
    }
  };
}

function Editor({ dialog, field, text }: { dialog: Shown; field: FieldRef; text: string }) {
  const { theirs, isGone, isLeaving } = dialog;

  const choose = (step: "useTheirs" | "keepMine"): void => {
    takeStep(step);
    field.current?.focus();
  };

  return (
    <div className="flex shrink-0 flex-col gap-3 pt-1">
      {isGone && (
        <p className="text-destructive-foreground text-sm" role="alert">
          {GONE}
        </p>
      )}
      {theirs && <Theirs onChoose={choose} theirs={theirs} />}
      <textarea
        aria-label="Notes"
        className={FIELD}
        onBlur={sendNotes}
        onChange={({ target }) => typeNotes(target.value, isLeaving)}
        onFocus={atEnd}
        placeholder={PLACEHOLDER}
        ref={field}
        value={text}
      />
      <Count text={text} />
    </div>
  );
}

export function NotesDialog({ dialog }: { dialog: Shown }) {
  const { name, isLeaving } = dialog;
  const field = useRef<HTMLTextAreaElement>(null);
  const text = useNotesOf(dialog);
  const canSave = useCanSave(dialog, text);
  const keep = useFocusOfLeaving(isLeaving, field);
  const press = usePress(isLeaving, canSave);

  return (
    <AlertDialog
      className="max-w-160"
      initialFocus={field}
      onCancel={() => !isLeaving && takeStep("leave")}
    >
      <div className="contents" onKeyDown={press}>
        <AlertDialogHeader>
          <AlertDialogTitle>{`Notes of “${name}”`}</AlertDialogTitle>
          <AlertDialogDescription>{ABOUT}</AlertDialogDescription>
          <Editor dialog={dialog} field={field} text={text} />
        </AlertDialogHeader>
        <AlertDialogFooter>
          {isLeaving ? <Leaving keep={keep} /> : <Saving canSave={canSave} />}
        </AlertDialogFooter>
      </div>
    </AlertDialog>
  );
}
