import { type KeyboardEvent, useEffect, useRef, useState } from "react";

import { intend, useSeen } from "../../link/store";
import type { BoxAct, Options } from "../../link/types";
import { pickerKey } from "./keys";
import {
  effortLines,
  litIn,
  modelLines,
  orderOf,
  partsOf,
  pickable,
  stepped,
  type Value,
} from "./lines";

type Side = "search" | "models" | "effort" | null;
type Cursors = { model: string | null; effort: string | null };

export const SEARCH = "options-search";
export const MODELS = "options-models";
export const EFFORTS = "options-effort";

const NOWHERE: Cursors = { model: null, effort: null };

const SIDES = new Map<string, Side>([
  [SEARCH, "search"],
  [MODELS, "models"],
  [EFFORTS, "effort"],
]);

function focusAt(...places: string[]): void {
  const found = places.map((place) => document.getElementById(place));

  found.find((element) => element !== null)?.focus();
}

function useFocus(hasEffort: boolean) {
  const awaitsEffort = useRef(false);

  useEffect(() => {
    const { activeElement } = document;

    if (awaitsEffort.current && hasEffort && activeElement?.id === SEARCH) {
      awaitsEffort.current = false;
      focusAt(EFFORTS);
    } else if (activeElement === document.body) {
      focusAt(SEARCH, EFFORTS);
    }
  });

  return {
    stay: (): void => {
      awaitsEffort.current = false;
    },
    toEffort: (isThere: boolean): void => {
      awaitsEffort.current = !isThere;
      focusAt(isThere ? EFFORTS : SEARCH);
    },
  };
}

function useLines(options: Options, query: string) {
  const ownName = useSeen(({ standing }) => standing.agent) ?? options.agent;
  const [order] = useState(() => orderOf(options));

  return { models: modelLines(options, { ownName, order, query }), efforts: effortLines(options) };
}

function useCursors(options: Options) {
  const [query, setQuery] = useState("");
  const [side, setSide] = useState<Side>(null);
  const [cursors, setCursors] = useState(NOWHERE);
  const { models, efforts } = useLines(options, query.trim());
  const isSearched = query.trim() !== "";
  const isOfModels = side === "search" || side === "models";
  const isModelLit = isOfModels && (cursors.model !== null || isSearched || side === "models");
  const litModel = isModelLit ? litIn(models, cursors.model, isSearched) : undefined;
  const litEffort = side === "effort" ? litIn(efforts, cursors.effort, false) : undefined;

  const step = (by: -1 | 1): void => {
    if (isOfModels) {
      setCursors({ ...cursors, model: stepped(models, { cursor: cursors.model, isSearched, by }) });
    } else {
      const effort = stepped(efforts, { cursor: cursors.effort, isSearched: false, by });

      setCursors({ ...cursors, effort });
    }
  };

  const search = (text: string): void => {
    setQuery(text);
    setCursors({ ...cursors, model: null });
  };

  const follow = ({ id }: Element): void => setSide(SIDES.get(id) ?? null);
  const set = (moved: Partial<Cursors>): void => setCursors({ ...cursors, ...moved });

  return { models, efforts, litModel, litEffort, query, side, step, search, follow, set };
}

export function usePicking(options: Options, thread: number) {
  const { set, ...shown } = useCursors(options);
  const { model, effort } = partsOf(options.own);
  const { stay, toEffort } = useFocus(effort !== undefined);
  const tell = (act: BoxAct): void => intend({ kind: "compose", thread, act });

  const pickModel = ({ key, choice: { agent, value } }: Value): void => {
    const isOwn = agent === options.agent;

    set({ model: key, effort: null });
    toEffort(isOwn && effort !== undefined);

    if (!isOwn) {
      tell({ kind: "pickAgent", agent, model: value });
    } else if (model && value !== null) {
      tell({ kind: "setOption", option: model.id, worth: { kind: "choice", value } });
    }
  };

  const pickEffort = ({ key, choice: { value } }: Value): void => {
    set({ effort: key });

    if (effort && value !== null) {
      tell({ kind: "setOption", option: effort.id, worth: { kind: "choice", value } });
    }
  };

  return { ...shown, pickEffort, pickModel, stay, tell };
}

export type Picking = ReturnType<typeof usePicking>;

export function pressOption(event: KeyboardEvent, picking: Picking): void {
  const { litEffort, litModel, models, pickEffort, pickModel, side, stay, step } = picking;
  const isInside = event.target instanceof Node && event.currentTarget.contains(event.target);
  const key = isInside ? pickerKey(event.nativeEvent) : null;

  if (isInside) {
    stay();
  }

  if (!key || (key.kind !== "number" && side === null)) {
    return;
  }

  event.preventDefault();

  if (key.kind === "step") {
    step(key.by);
  } else if (key.kind === "number") {
    const value = pickable(models)[key.number - 1];

    if (value) {
      pickModel(value);
    }
  } else if (litEffort) {
    pickEffort(litEffort);
  } else if (litModel) {
    pickModel(litModel);
  }
}
