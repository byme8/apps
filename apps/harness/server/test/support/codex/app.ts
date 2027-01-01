import { relative, resolve } from "node:path";

import type { Called, HarnessCall } from "../../../src/protocol";
import type { Client, Heard } from "../client";

type Of<Kind extends HarnessCall["kind"]> = Extract<HarnessCall, { kind: Kind }>;
type Answers = { [Kind in HarnessCall["kind"]]?: (what: Of<Kind>) => Partial<Called> };

const SOURCE = /\.(?:rs|tsx?)$/;

function changedIn(folder: string) {
  return [{ path: resolve(folder, "src/link.rs"), old: "fn a() {}", new: "fn b() {}" }];
}

function indexedOf({ folder, paths }: Of<"indexedFiles">): Partial<Called> {
  const found = paths.flatMap((path, at) => {
    const address = relative(folder, resolve(folder, path));

    return SOURCE.test(address) && !address.startsWith("..") ? [{ at, address, inside: 0 }] : [];
  });

  return { text: JSON.stringify(found) };
}

export class PlayedApp {
  readonly calls: HarnessCall[] = [];
  allows = false;
  allowed = 0;

  readonly answers: Answers = {
    indexedFiles: indexedOf,
    compareSources: () => ({ text: JSON.stringify({ files: [], leftOut: 0 }) }),
    planEdit: ({ folder }) => ({ files: changedIn(folder) }),
    editSymbols: ({ folder }) => ({ text: "Written.", files: changedIn(folder) }),
  };

  constructor(private readonly client: Client) {
    client.onEvent = (heard) => this.took(heard);
  }

  of<Kind extends HarnessCall["kind"]>(kind: Kind): Of<Kind>[] {
    return this.calls.filter((what): what is Of<Kind> => what.kind === kind);
  }

  private took({ thread, event, data }: Heard): void {
    if (event === "permission" && this.allows) {
      this.allowed += 1;
      void this.client.call("answer", { thread, request: data.request, choice: "allow" });
    }

    if (event !== "harnessCall") {
      return;
    }

    const { call, what } = data;
    const answer = this.answers[what.kind] as ((asked: HarnessCall) => Partial<Called>) | undefined;
    const told = { text: "Done.", failed: false, ...answer?.(what) };

    this.calls.push(what);
    void this.client.call("called", { thread, call, ...told });
  }
}
