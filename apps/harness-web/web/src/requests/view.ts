import { create } from "zustand";

import { useField } from "../composer/typed";
import type { Seen } from "../link/apply";
import { intendHere, useRequests, useSeen } from "../link/store";
import type { Question, Request } from "../link/types";
import { isCommented, whereFocusIs, willMove } from "./focus";
import {
  asksQuestions,
  canGoOn,
  firstToAnswer,
  next,
  type Place,
  showing,
  stepOf,
  walked,
} from "./shown";

type View = { places: ReadonlyMap<number, Place>; isAnswering: boolean; room: number };
type Heard = { thread: number | null; requests: Request[] };

export type Asked = {
  key: string;
  request: number;
  at: number;
  questions: Question[];
  question: Question;
};

export const MOVE_ON_MS = 200;
const SHORT_PANE = 340;

let moving: ReturnType<typeof setTimeout> | undefined;
let heard: Heard = { thread: null, requests: [] };
let closing: number | null = null;

export const useView = create<View>()(() => ({ places: new Map(), isAnswering: false, room: 0 }));

export function stay(): void {
  clearTimeout(moving);
  moving = undefined;
}

function put(thread: number, place: Place | undefined): void {
  const places = new Map(useView.getState().places);

  if (place) {
    places.set(thread, place);
  } else {
    places.delete(thread);
  }

  useView.setState({ places });
}

function shownNow() {
  const { scope, standing } = useSeen.getState();
  const place = scope ? useView.getState().places.get(scope.thread) : undefined;

  return scope && place && { thread: scope.thread, requests: standing.requests, place };
}

function change(make: (requests: Request[], place: Place) => Place, takesFocus = false): void {
  const now = shownNow();
  const place = now && make(now.requests, now.place);

  if (now && place && place !== now.place) {
    stay();
    willMove(takesFocus);
    put(now.thread, place);
  }
}

function heed({ scope, standing: { requests } }: Seen): void {
  const thread = scope?.thread ?? null;
  const isSwitch = thread !== heard.thread;

  if (!isSwitch && requests === heard.requests) {
    return;
  }

  heard = { thread, requests };

  const before = thread === null ? undefined : useView.getState().places.get(thread);
  const isWritten = useField.getState().text.trim() !== "";
  const isInUse = isCommented() || (isWritten && whereFocusIs() === "message");
  const isTyping = !isSwitch && isInUse;
  const place = next(requests, before, isTyping);
  const isTurned = place?.shown !== before?.shown;

  if (isSwitch || isTurned) {
    stay();
    willMove(isTurned && before !== undefined && before.shown === closing);
    closing = null;
  }

  if (thread !== null && place !== before) {
    put(thread, place);
  }
}

export function followRequests(): () => void {
  heed(useSeen.getState());

  return useSeen.subscribe(heed);
}

export function toggle(): void {
  const { requests, place } = shownNow() ?? {};
  const request = requests?.find(({ id }) => id === place?.shown);
  const takesFocus = place?.isFolded === true && asksQuestions(request);

  change((_, shown) => ({ ...shown, isFolded: !shown.isFolded }), takesFocus);
}

export function walk(by: -1 | 1): void {
  change((requests, place) => walked(requests, place, by));
}

export function reveal(): void {
  const index = firstToAnswer(heard.requests);
  const request = heard.requests[index];

  if (request) {
    change((_, place) => showing(place, { request, index }, false), asksQuestions(request));
  }
}

export function showRequest(id: number): void {
  change((requests, place) => {
    const index = requests.findIndex((request) => request.id === id);
    const request = requests[index];

    return request ? showing(place, { request, index }, false) : place;
  });
}

function turnTo(request: number, at: number): void {
  change((_, place) => ({ ...place, steps: { ...place.steps, [request]: at } }), true);
}

function askedIn(thread: number, requests: Request[], place: Place): Asked | undefined {
  const request = requests.find(({ id }) => id === place.shown);

  if (!request || place.isFolded || request.ask.kind !== "questions") {
    return undefined;
  }

  const { id, ask } = request;
  const at = stepOf(place, request);
  const question = ask.questions[at];
  const key = `${thread} ${id} ${at}`;

  return question && { key, request: id, at, questions: ask.questions, question };
}

function asked(): Asked | undefined {
  const now = shownNow();

  return now ? askedIn(now.thread, now.requests, now.place) : undefined;
}

export function goOn(own: string): void {
  const now = asked();

  if (!now || !canGoOn(now.questions, now.at, own)) {
    return;
  }

  const { request, at, questions } = now;

  if (at + 1 < questions.length) {
    turnTo(request, at + 1);
  } else {
    closing = request;
    intendHere((thread) => ({ kind: "reply", thread, request }));
  }
}

export function goBack(): void {
  const now = asked();

  if (now && now.at > 0) {
    turnTo(now.request, now.at - 1);
  }
}

export function decline(request: number): void {
  closing = request;
  intendHere((thread) => ({ kind: "decline", thread, request }));
}

export function choose(choice: number, movesOn: boolean): void {
  const now = asked();

  if (!now || choice >= now.question.options.length) {
    return;
  }

  const { request, at, questions, question } = now;
  const offered = { kind: "offered", at: choice } as const;

  stay();
  intendHere((thread) => ({ kind: "pick", thread, request, question: at, choice: offered }));

  if (movesOn && !question.isMultiple && at + 1 < questions.length) {
    moving = setTimeout(() => turnTo(request, at + 1), MOVE_ON_MS);
  }
}

export function typeOther(text: string): void {
  const now = asked();

  stay();

  if (now) {
    const { request, at: question } = now;

    intendHere((thread) => ({ kind: "typeOther", thread, request, question, text }));
  }
}

export function usePlace(): Place | undefined {
  const thread = useSeen(({ scope }) => scope?.thread);

  return useView(({ places }) => (thread === undefined ? undefined : places.get(thread)));
}

export function useAsked(): Asked | undefined {
  const thread = useSeen(({ scope }) => scope?.thread);
  const requests = useRequests();
  const place = usePlace();

  return thread === undefined || !place ? undefined : askedIn(thread, requests, place);
}

export function useIsShort(): boolean {
  return useView(({ room }) => room > 0 && room <= SHORT_PANE);
}
