import { intendHere } from "../../link/store";
import { addPictures } from "./add";

type Pasted = {
  clipboardData: Pick<DataTransfer, "files" | "getData"> | null;
  preventDefault: () => void;
};

const PICTURES = new Set(["image/png", "image/jpeg", "image/gif", "image/webp"]);

export function onPaste(event: Pasted): void {
  const { clipboardData } = event;
  const files = [...(clipboardData?.files ?? [])];

  if (files.length === 0 || clipboardData?.getData("text/plain")) {
    return;
  }

  event.preventDefault();

  if (files.every(({ type }) => PICTURES.has(type))) {
    void addPictures(files);
  } else {
    intendHere((thread) => ({ kind: "compose", thread, act: { kind: "pasteFiles" } }));
  }
}
