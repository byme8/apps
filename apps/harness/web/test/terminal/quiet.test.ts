import { type IFunctionIdentifier, Terminal } from "@xterm/xterm";
import { expect, test, vi } from "vitest";

import { quiet } from "../../src/terminal/quiet";

type Params = (number | number[])[];
type Handler = (params: Params) => boolean | Promise<boolean>;

function nameOf({ prefix = "", intermediates = "", final }: IFunctionIdentifier): string {
  return prefix + intermediates + final;
}

function handlers() {
  const csi = new Map<string, Handler>();
  const write = vi.fn();
  const nothing = { dispose: () => {} };

  const parser = {
    registerCsiHandler: (id: IFunctionIdentifier, run: Handler) => {
      csi.set(nameOf(id), run);

      return nothing;
    },
    registerDcsHandler: () => nothing,
    registerOscHandler: () => nothing,
  };

  quiet({ parser, write } as unknown as Pick<Terminal, "parser" | "write">);

  return { csi, write };
}

test("a question to the terminal is the core's to answer", () => {
  const { csi } = handlers();

  for (const name of ["c", ">c", "n", "?n", "$p", "?$p"]) {
    expect(csi.get(name)?.([6]), name).toBe(true);
  }
});

test("the mouse is not reported, and other modes pass", () => {
  const { csi, write } = handlers();
  const modes = csi.get("?h");

  expect(modes?.([1000, 1006])).toBe(true);
  expect(modes?.([2004])).toBe(false);
  expect(write).not.toHaveBeenCalled();
  expect(modes?.([1049, 1002])).toBe(false);
  expect(write).toHaveBeenCalledOnce();
});
