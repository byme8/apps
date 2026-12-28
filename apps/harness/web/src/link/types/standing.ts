export type Standing = {
  agent: string;
  folder: string;
  phase: Phase;
  inTurn: boolean;
  status: string | null;
  activity: string | null;
  preparing: string | null;
  trouble: Trouble | null;
  requests: Array<Request>;
};

export type Phase = "loading" | "ready" | "working" | "stopped";

export type Trouble = {
  title: Array<Piece>;
  detail: Array<Piece>;
  stderr: string;
  helps: Array<Help>;
};

export type Piece = { text: string; isCode: boolean };

export type Help = "remove" | "settings";

export type Request = { id: number; entry: number | null; title: string; ask: Ask };

export type Ask =
  | { kind: "permission"; question: string; choices: Array<Offered> }
  | { kind: "questions"; questions: Array<Question>; isReady: boolean };

export type Offered = { id: string; name: string; allows: boolean };

export type Question = {
  header: string;
  text: string;
  isMultiple: boolean;
  options: Array<Offer>;
  picked: Array<number>;
  isOther: boolean;
  typed: string;
};

export type Offer = { label: string; description: string; preview: string | null };

export type Composed = { number: number; text: string; given: Array<Given> };

export type Given = { number: number; text: string };
