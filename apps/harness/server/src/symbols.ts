export type SymbolChange =
  | { kind: "replace"; address: string; text: string }
  | { kind: "change"; address: string; old: string; new: string }
  | { kind: "delete"; address: string }
  | { kind: "insert"; address: string; place: "before" | "after"; text: string }
  | { kind: "create"; path: string; text: string };

type Look = { folder: string; from?: number | undefined; without?: string[] | undefined };

export type LookCall =
  | (Look & { kind: "outline"; paths?: string[] | undefined })
  | (Look & { kind: "readSymbol"; address: string })
  | (Look & { kind: "searchSymbols"; query: string })
  | (Look & { kind: "symbolUses"; text: string; partial?: boolean | undefined });

export type SymbolCall =
  | LookCall
  | { kind: "planEdit"; folder: string; changes: SymbolChange[] }
  | { kind: "editSymbols"; folder: string; changes: SymbolChange[]; approved: string[] };

export type SourceCall =
  | { kind: "indexedFiles"; folder: string; paths: string[] }
  | { kind: "sourceFiles"; folder: string }
  | { kind: "keepSources"; folder: string; run: string }
  | { kind: "compareSources"; run: string };

export type IndexCall = SymbolCall | SourceCall;

export const SYMBOL_CARDS: Record<SymbolCall["kind"], "read" | "search" | "edit"> = {
  outline: "read",
  readSymbol: "read",
  searchSymbols: "search",
  symbolUses: "search",
  planEdit: "edit",
  editSymbols: "edit",
};

export function isSymbolCall(call: { kind: string }): call is SymbolCall {
  return Object.hasOwn(SYMBOL_CARDS, call.kind);
}

export function pathOfAddress(address: string): string {
  return address.split("#", 1)[0] ?? "";
}

export function changedPaths(changes: unknown): string[] {
  const paths = (Array.isArray(changes) ? changes : []).map((change: unknown) => {
    const { address, path } = (change ?? {}) as Record<string, unknown>;
    const given = typeof address === "string" ? pathOfAddress(address) : path;

    return typeof given === "string" ? given : "";
  });

  return [...new Set(paths.filter(Boolean))];
}
