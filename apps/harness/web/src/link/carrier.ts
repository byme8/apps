import { byBrowser } from "./browser";
import type { Batch, Intent } from "./types";
import type { Upload } from "./upload";
import { byWindow } from "./window";

export type Carrier = {
  subscribe: (heard: (batch: Batch) => void) => void;
  intend: (intent: Intent) => void;
  upload: (upload: Upload) => Promise<void>;
};

export const carrier: Carrier = "__TAURI_INTERNALS__" in window ? byWindow() : byBrowser();
