import { type KeyboardEvent, useEffect, useRef, useState } from "react";

import { intend } from "../../link/store";
import type { BoxAct, Options } from "../../link/types";
import { pickerKey } from "./keys";
import {
  type Agent,
  agentsOf,
  effortLines,
  litIn,
  modelLines,
  partsOf,
  pickable,
  stepped,
  type Value,
} from "./lines";

type Side = "agents" | "search" | "models" | "effort" | null;
type Cursors = { model: string | null; effort: string | null };

export const AGENTS = "options-agents";
export const SEARCH = "options-search";
export const MODELS = "options-models";
export const EFFORTS = "options-effort";

const NOWHERE: Cursors = { model: null, effort: null };

const SIDES = new Map<string, Side>([
  [AGENTS, "agents"],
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

function useLists(options: Options, query: string) {
  const [wanted, show] = useState(options.agent);
  const agents = agentsOf(options);
  const named = (name: string): Agent | undefined => agents.find(({ id }) => id === name);

  const shown = named(wanted) ?? named(options.agent) ?? agents[0];
  const models = shown ? modelLines(shown, query) : [];
  const efforts = shown?.isOwn ? effortLines(options) : [];

  return { lists: { agents, shown, models, efforts }, show };
}

function useSide() {
  const [side, setSide] = useState<Side>(null);

  return { side, follow: ({ id }: Element): void => setSide(SIDES.get(id) ?? null) };
}

function useCursors(options: Options) {
  const [query, setQuery] = useState("");
  const { side, follow } = useSide();
  const [cursors, setCursors] = useState(NOWHERE);
  const { lists, show } = useLists(options, query.trim());
  const { agents, shown, models, efforts } = lists;
  const isSearched = query.trim() !== "";
  const isOfModels = side === "search" || side === "models";
  const isModelLit = isOfModels && (cursors.model !== null || isSearched || side === "models");
  const litModel = isModelLit ? litIn(models, cursors.model, isSearched) : undefined;
  const litEffort = side === "effort" ? litIn(efforts, cursors.effort, false) : undefined;

  const showAgent = (id: string): void => {
    show(id);
    setCursors(NOWHERE);
  };

  const step = (by: -1 | 1): void => {
    if (side === "agents") {
      showAgent((shown && agents[agents.indexOf(shown) + by]?.id) ?? shown?.id ?? "");
    } else if (isOfModels) {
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

  const set = (moved: Partial<Cursors>): void => setCursors({ ...cursors, ...moved });

  const lit = { litModel, litEffort, query, side };

  return { ...lists, ...lit, showAgent, step, search, follow, set };
}

export function usePicking(options: Options, thread: number) {
  const { set, ...shown } = useCursors(options);
  const { model, effort } = partsOf(options.own);
  const { stay, toEffort } = useFocus(shown.efforts.length > 0);
  const tell = (act: BoxAct): void => intend({ kind: "compose", thread, act });

  const pickModel = ({ key, choice: { agent, value } }: Value): void => {
    const isOwn = agent === options.agent;

    set({ model: key, effort: null });
    toEffort(isOwn && shown.efforts.length > 0);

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

const COLUMNS = [AGENTS, MODELS, EFFORTS];
const PLACES = { agents: 0, search: 1, models: 1, effort: 2 };

function isAtEdge(field: EventTarget, by: -1 | 1): boolean {
  if (!(field instanceof HTMLInputElement)) {
    return true;
  }

  const { selectionStart, selectionEnd, value } = field;

  return selectionStart === selectionEnd && selectionStart === (by < 0 ? 0 : value.length);
}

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

  if (key.kind === "move" && !isAtEdge(event.target, key.by)) {
    return;
  }

  event.preventDefault();

  if (key.kind === "step") {
    step(key.by);
  } else if (key.kind === "move") {
    focusAt(COLUMNS[PLACES[side ?? "search"] + key.by] ?? "");
  } else if (key.kind === "number") {
    const value = pickable(models)[key.number - 1];

    if (value) {
      pickModel(value);
    }
  } else if (side === "agents") {
    focusAt(MODELS);
  } else if (litEffort) {
    pickEffort(litEffort);
  } else if (litModel) {
    pickModel(litModel);
  }
}
