import { Channel, invoke } from "@tauri-apps/api/core";

import type { Carrier } from "./carrier";
import type { Batch, Intent } from "./types";
import { uploadByWindow } from "./upload";

type Taken = () => void;

const waiting: Array<Intent | Taken> = [];
let isBusy = false;
let isLeaving = false;

function report(problem: unknown): void {
  console.error("the core did not take a command", problem);
}

function call(intent: Intent): Promise<void> {
  return invoke<void>("intend", { intent }).catch(report);
}

function callNext(): void {
  const next = waiting.shift();

  isBusy = next !== undefined;

  if (typeof next === "function") {
    next();
    callNext();
  } else if (next) {
    void call(next).then(callNext);
  }
}

function intendInOrder(intent: Intent): void {
  if (isLeaving) {
    void call(intent);

    return;
  }

  waiting.push(intent);

  if (!isBusy) {
    callNext();
  }
}

function whenTaken(): Promise<void> {
  return new Promise((taken) => {
    if (isBusy) {
      waiting.push(taken);
    } else {
      taken();
    }
  });
}

function leave(): void {
  isLeaving = true;

  for (const next of waiting.splice(0)) {
    if (typeof next === "function") {
      next();
    } else {
      void call(next);
    }
  }
}

export function byWindow(): Carrier {
  window.addEventListener("pagehide", leave);

  window.addEventListener("pageshow", () => {
    isLeaving = false;
  });

  return {
    subscribe: (heard) => {
      const changes = new Channel<Batch>(heard);

      invoke("subscribe", { changes }).catch(report);
    },
    intend: intendInOrder,
    upload: (upload) => whenTaken().then(() => uploadByWindow(upload)),
  };
}
