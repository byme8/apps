import "@xterm/xterm/css/xterm.css";

import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { FitAddon } from "@xterm/addon-fit";
import { Unicode11Addon } from "@xterm/addon-unicode11";
import { Terminal } from "@xterm/xterm";

import { intend } from "../link/store";
import type { TerminalAct } from "../link/types";
import { frameOf } from "./bytes";
import { watchTerminal } from "./carrier";
import { coloursOf } from "./colours";
import { escapeOf, keyOf } from "./keys";
import { quiet } from "./quiet";
import { takeInPieces } from "./taking";

type Act = (act: TerminalAct) => void;

const FONT = 'ui-monospace, "SF Mono", Menlo, Consolas, monospace';
const FONT_SIZE = 12.5;
const ROW = 18;
const SCROLLBACK = 10_000;
const ESCAPE = "\u001b";
const RESET = `${ESCAPE}c`;
const LEAST = { cols: 2, rows: 1 };
const WORD_ENDS = ",│`|:\"' ()[]{}<>\t";

function lineHeight(): number {
  const pen = new OffscreenCanvas(1, 1).getContext("2d");
  const ratio = window.devicePixelRatio;

  if (!pen) {
    return 1;
  }

  pen.font = `${FONT_SIZE}px ${FONT}`;

  const { fontBoundingBoxAscent, fontBoundingBoxDescent } = pen.measureText("W");
  const letter = Math.ceil((fontBoundingBoxAscent + fontBoundingBoxDescent) * ratio);

  return Math.max(1, (ROW * ratio + 0.01) / letter);
}

function makeTerminal(): Terminal {
  return new Terminal({
    allowProposedApi: true,
    altClickMovesCursor: false,
    cursorBlink: false,
    cursorInactiveStyle: "outline",
    cursorStyle: "block",
    drawBoldTextInBrightColors: false,
    fontFamily: FONT,
    fontSize: FONT_SIZE,
    fontWeightBold: 600,
    lineHeight: lineHeight(),
    macOptionIsMeta: true,
    rightClickSelectsWord: false,
    scrollback: SCROLLBACK,
    theme: coloursOf(getComputedStyle(document.documentElement)),
    wordSeparator: WORD_ENDS,
  });
}

function followKeys(term: Terminal, act: Act): void {
  term.attachCustomKeyEventHandler((event) => {
    if (event.type !== "keydown" || isOfInputMethod(event)) {
      return true;
    }

    const meant = keyOf(event, term.hasSelection());
    const bytes = meant === "shell" ? escapeOf(event) : null;

    if (meant === "app") {
      return false;
    }

    if (meant === "copy") {
      if (term.hasSelection()) {
        intend({ kind: "copyText", text: term.getSelection() });
        term.clearSelection();
      }
    } else if (meant === "paste") {
      intend({ kind: "paste" });
    } else if (bytes === null) {
      return true;
    } else {
      term.scrollToBottom();
      act({ kind: "type", text: bytes, isBinary: false });
    }

    event.preventDefault();

    return false;
  });
}

function followPaste(term: Terminal, element: HTMLElement): void {
  const paste = (event: ClipboardEvent): void => {
    event.preventDefault();
    event.stopPropagation();
    term.paste((event.clipboardData?.getData("text/plain") ?? "").replaceAll(ESCAPE, ""));
  };

  element.addEventListener("paste", paste, true);
}

function followColours(term: Terminal): () => void {
  const root = document.documentElement;

  const watcher = new MutationObserver(() => {
    term.options.theme = coloursOf(getComputedStyle(root));
  });

  watcher.observe(root, { attributeFilter: ["class"] });

  return () => watcher.disconnect();
}

function followSize(term: Terminal, element: HTMLElement, act: Act): () => void {
  const fit = new FitAddon();

  const refit = (): void => {
    const size = fit.proposeDimensions();

    if (!size || !Number.isFinite(size.cols) || !Number.isFinite(size.rows)) {
      return;
    }

    const cols = Math.max(LEAST.cols, size.cols);
    const rows = Math.max(LEAST.rows, size.rows);

    if (element.clientHeight > 0 && (cols !== term.cols || rows !== term.rows)) {
      term.resize(cols, rows);
      act({ kind: "size", cols, rows });
    }
  };

  term.loadAddon(fit);
  refit();

  const watcher = new ResizeObserver(refit);

  watcher.observe(element);

  return () => watcher.disconnect();
}

function followBytes(term: Terminal, thread: number, act: Act): () => void {
  const taking = takeInPieces(
    (piece, written) => term.write(piece, written),
    (view, bytes) => act({ kind: "taken", view, bytes }),
  );

  return watchTerminal({ thread, cols: term.cols, rows: term.rows }, (bytes) => {
    const frame = frameOf(bytes);

    if (frame?.isWhole) {
      term.write(RESET);
      taking.begin(frame.view);
    }

    if (frame) {
      taking.take(frame.content);
    }
  });
}

export function openScreen(element: HTMLElement, thread: number) {
  const term = makeTerminal();
  const act: Act = (what) => intend({ kind: "terminal", thread, act: what });

  term.loadAddon(new Unicode11Addon());
  term.unicode.activeVersion = "11";
  quiet(term);
  term.open(element);
  term.textarea?.setAttribute("aria-label", "Terminal");
  followKeys(term, act);
  followPaste(term, element);
  term.onData((text) => act({ kind: "type", text, isBinary: false }));
  term.onBinary((text) => act({ kind: "type", text, isBinary: true }));

  const stops = [
    followColours(term),
    followSize(term, element, act),
    followBytes(term, thread, act),
  ];

  return {
    focus: () => term.focus(),
    close: () => {
      stops.forEach((stop) => stop());
      term.dispose();
    },
  };
}
