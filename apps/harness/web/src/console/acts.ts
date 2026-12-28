import { flushSync } from "react-dom";

import { intendFurther, useFurther } from "../link/further";
import type {
  ConsoleAct,
  Control,
  Ending,
  Filled,
  Group,
  KindForm,
  RunningTool,
  Speed,
} from "../link/types";
import { startOf } from "./forms/starts";
import { keepHere, keptOf, nextForm, threadHere, unfold, useKept } from "./keep";
import { focusKind, focusSave, startTyping } from "./places";

type Now = { thread: number; speed: Speed };

function act(make: (now: Now) => ConsoleAct): void {
  const thread = threadHere();

  if (thread !== null) {
    const { speed } = useKept.getState();

    intendFurther({ kind: "console", act: make({ thread, speed }) });
  }
}

export function play(scenario: string): void {
  const { hold } = useKept.getState();

  act((now) => ({ kind: "play", ...now, scenario, hold: hold > 0 ? hold : null }));
}

export function control(asked: Control): void {
  act(({ thread }) => ({ kind: "control", thread, control: asked }));
}

export function say(): void {
  const { reply } = keptOf(threadHere());
  const { state } = useFurther.getState().console;

  if (state?.why.act === null && reply.trim() !== "") {
    act((now) => ({ kind: "say", ...now, text: reply }));
    keepHere(() => ({ reply: "" }));
  }
}

export function end(how: Ending): void {
  act((now) => ({ kind: "end", ...now, how }));
}

export function takeBack(request: string): void {
  act((now) => ({ kind: "takeBack", ...now, request }));
}

export function finish({ id, output }: RunningTool, hasFailed: boolean): void {
  const written = keptOf(threadHere()).outputs[id] ?? output;

  act((now) => ({ kind: "finish", ...now, tool: id, hasFailed, output: written }));
}

export function closeForm(): void {
  const { form } = keptOf(threadHere());

  flushSync(() => keepHere(() => ({ form: null })));

  if (form) {
    focusKind(form.filled.kind);
  }
}

export function toggleForm(kind: KindForm): void {
  if (keptOf(threadHere()).form?.filled.kind === kind.kind) {
    closeForm();
  } else {
    flushSync(() => keepHere(() => ({ form: { ...nextForm(), filled: startOf(kind) } })));
    startTyping("act");
  }
}

export function fill(change: Partial<Filled>): void {
  keepHere(({ form }) => ({
    form: form && { ...form, isSent: false, filled: { ...form.filled, ...change } },
  }));
}

export function sendForm(): void {
  const { form } = keptOf(threadHere());

  if (form && !form.isSent) {
    const { number, filled } = form;

    keepHere(() => ({ form: { ...form, isSent: true } }));
    act((now) => ({ kind: "use", ...now, form: number, filled }));
  }
}

export function openSave(): void {
  flushSync(() => keepHere(() => ({ save: { ...nextForm(), name: "", about: "" } })));
  startTyping("log");
}

export function closeSave(): void {
  flushSync(() => keepHere(() => ({ save: null })));
  focusSave();
}

export function fillSave(change: { name?: string; about?: string }): void {
  keepHere(({ save }) => ({
    save: save && { ...save, ...change, problem: null, isSent: false },
  }));
}

export function sendSave(): void {
  const { save } = keptOf(threadHere());
  const { state } = useFurther.getState().console;

  if (save && !save.isSent && state?.why.takeBack === null) {
    const { number, name, about } = save;

    keepHere(() => ({ save: { ...save, isSent: true } }));
    act(({ thread }) => ({ kind: "save", thread, form: number, name, about }));
  }
}

export function toggleGroup(group: Group): void {
  const { open } = useKept.getState();

  if (open.includes(group)) {
    useKept.setState({ open: open.filter((one) => one !== group) });
  } else {
    unfold(group);
  }
}
