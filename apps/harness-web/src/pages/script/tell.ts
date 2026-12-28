export type Place = { x: number; y: number };

type Pressed = {
  key: string;
  code: string;
  ctrl: boolean;
  meta: boolean;
  shift: boolean;
  alt: boolean;
};

type Told =
  | { kind: "height"; height: number }
  | { kind: "blocked"; hosts: string[] }
  | { kind: "offer"; text: string }
  | { kind: "link"; url: string }
  | ({ kind: "key" } & Pressed)
  | ({ kind: "scrolled" } & Place)
  | { kind: "placed" }
  | { kind: "pressed" };

export const host = window.parent;

export function tell(what: Told): void {
  host.postMessage({ harness: what }, "*");
}
