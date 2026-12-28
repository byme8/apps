import { create } from "zustand";

import { type Further, type Used, useFurther } from "../link/further";
import type { Filled, Group, Speed } from "../link/types";
import { focusForm, focusReply } from "./places";

export type OpenForm = {
  number: number;
  filled: Filled;
  problem: string | null;
  isSent: boolean;
};

export type SaveForm = Omit<OpenForm, "filled"> & { name: string; about: string };

export type Kept = {
  form: OpenForm | null;
  save: SaveForm | null;
  reply: string;
  outputs: Record<string, string>;
};

type Keeping = { desks: Record<number, Kept>; speed: Speed; hold: number; open: Group[] };

const BLANK: Kept = { form: null, save: null, reply: "", outputs: {} };

export const useKept = create<Keeping>()(() => ({ desks: {}, speed: "real", hold: 0, open: [] }));

let forms = 0;

export function nextForm(): Omit<OpenForm, "filled"> {
  forms += 1;

  return { number: forms, problem: null, isSent: false };
}

export function threadHere(): number | null {
  return useFurther.getState().console.state?.thread ?? null;
}

export function keptOf(thread: number | null): Kept {
  return (thread === null ? undefined : useKept.getState().desks[thread]) ?? BLANK;
}

export function useHere<Part>(pick: (kept: Kept) => Part): Part {
  const thread = useFurther((seen) => seen.console.state?.thread ?? null);

  return useKept(({ desks }) => pick((thread === null ? undefined : desks[thread]) ?? BLANK));
}

export function keep(thread: number | null, change: (kept: Kept) => Partial<Kept>): void {
  if (thread !== null) {
    const kept = keptOf(thread);

    useKept.setState(({ desks }) => ({
      desks: { ...desks, [thread]: { ...kept, ...change(kept) } },
    }));
  }
}

export function keepHere(change: (kept: Kept) => Partial<Kept>): void {
  keep(threadHere(), change);
}

export function unfold(group: Group): void {
  useKept.setState(({ open }) => ({ open: [...open.filter((one) => one !== group), group] }));
}

function eachDesk(run: (kept: Kept, thread: number) => void): void {
  for (const [thread, kept] of Object.entries(useKept.getState().desks)) {
    run(kept, Number(thread));
  }
}

function close(thread: number, isSaved: boolean): void {
  keep(thread, () => (isSaved ? { save: null } : { form: null }));

  if (isSaved) {
    unfold("saved");
  }

  if (thread === threadHere()) {
    focusReply();
  }
}

function settle({ form: number, problem }: Used): void {
  eachDesk(({ form, save }, thread) => {
    const isSaved = save?.number === number;
    const said = { problem, isSent: false };

    if (!isSaved && form?.number !== number) {
      return;
    }

    if (problem === null) {
      close(thread, isSaved);
    } else if (isSaved) {
      keep(thread, () => ({ save: { ...save, ...said } }));
    } else if (form) {
      keep(thread, () => ({ form: { ...form, ...said } }));
    }

    if (problem !== null && thread === threadHere()) {
      focusForm(isSaved ? "log" : "act");
    }
  });
}

function takeBackSent(): void {
  eachDesk(({ form, save }, thread) => {
    if (form?.isSent || save?.isSent) {
      keep(thread, () => ({
        form: form && { ...form, isSent: false },
        save: save && { ...save, isSent: false },
      }));
    }
  });
}

function forgetEnded({ console: { state } }: Further): void {
  const { outputs } = keptOf(state?.thread ?? null);
  const isOpen = ([id]: [string, string]) => state?.tools.some((tool) => tool.id === id);

  if (state && !Object.entries(outputs).every(isOpen)) {
    keep(state.thread, () => ({
      outputs: Object.fromEntries(Object.entries(outputs).filter(isOpen)),
    }));
  }
}

export function followAnswers(): () => void {
  return useFurther.subscribe((now, was) => {
    now.console.used.forEach(settle);

    if (now.console.state === was.console.state) {
      return;
    }

    forgetEnded(now);

    if (now.console.state?.why.takeBack) {
      takeBackSent();
    }

    if (now.console.state?.thread !== was.console.state?.thread) {
      focusReply();
    }
  });
}
